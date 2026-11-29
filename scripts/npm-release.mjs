#!/usr/bin/env node
// Publishes the npm release and verifies exact registry evidence for every package version.
//
// A publish result is not evidence: npm can exit non-zero after writing a transparency-log entry
// for a package that never landed, and it can exit zero while the registry never serves the upload.
// Every decision here comes from the registry's exact `name@version` endpoint instead.
//
// One run writes at most once per initially absent package. The post-publish wait is read-only; if
// the accepted upload never becomes visible, the run fails rather than trying a second write. A
// later run skips every version already proven live.
//
// Verdicts: present (the exact endpoint served this name and version), absent (HTTP 404), uncertain
// (anything else, including malformed or mismatched JSON). Exit codes: 0 verified, 1 incomplete,
// 2 uncertain.
import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import process from "node:process";
import { pathToFileURL } from "node:url";

/** Every package the release publishes, in dependency order: platforms, launcher, skill. */
export const RELEASE_PACKAGES = Object.freeze([
	...[
		"darwin-arm64",
		"darwin-x64",
		"linux-arm64-gnu",
		"linux-arm64-musl",
		"linux-x64-gnu",
		"linux-x64-musl",
		"win32-arm64-msvc",
		"win32-x64-msvc",
	].map((suffix) => ({
		name: `@monostyle-rs/cli-${suffix}`,
		directory: `packages/monostyle__cli-${suffix}`,
	})),
	{ name: "@monostyle-rs/cli", directory: "packages/monostyle__cli" },
	{ name: "@monostyle-rs/skill", directory: "packages/monostyle__skill" },
]);

const PRESENT = "present";
const ABSENT = "absent";
const UNCERTAIN = "uncertain";
const DEFAULT_REGISTRY = "https://registry.npmjs.org";
const MAX_PROBES = 60;
const REQUEST_TIMEOUT_MS = 10_000;
// Leave enough of the window for a request to finish; a 1ms tail attempt only manufactures a
// timeout that turns a clean run of 404s into uncertainty.
const MIN_PROBE_BUDGET_MS = 100;

/** A failure whose exit code distinguishes an incomplete release from an unreadable registry. */
class ReleaseError extends Error {
	constructor(message, exitCode) {
		super(message);
		this.exitCode = exitCode;
	}
}

/** Reads the ten release manifests and proves they describe one version. */
function readReleasePackages(root, expectedVersion) {
	const packages = RELEASE_PACKAGES.map(({ name, directory }) => {
		const manifestPath = path.join(root, directory, "package.json");
		let manifest;

		try {
			manifest = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
		} catch (error) {
			throw new ReleaseError(`cannot read ${manifestPath}: ${error.message}`, 1);
		}

		if (manifest.name !== name) {
			throw new ReleaseError(
				`${manifestPath} declares ${manifest.name}, expected ${name}`,
				1,
			);
		}

		if (typeof manifest.version !== "string" || manifest.version === "") {
			throw new ReleaseError(`${manifestPath} has no string version`, 1);
		}

		return { name, version: manifest.version, directory };
	});

	const versions = new Set(packages.map(({ version }) => version));

	if (versions.size !== 1) {
		throw new ReleaseError(
			`release manifests disagree on the version: ${
				packages.map(({ name, version }) => `${name}@${version}`).join(", ")
			}`,
			1,
		);
	}

	const [version] = versions;

	if (expectedVersion && expectedVersion !== version) {
		throw new ReleaseError(
			`release manifests are at ${version}, the tag says ${expectedVersion}`,
			1,
		);
	}

	return packages;
}

/** Asks the exact version endpoint whether this package version exists. */
async function probeVersion({ name, version, registryUrl, timeoutMs }) {
	const encodedName = encodeURIComponent(name).replaceAll("%2F", "%2f");
	const url = `${registryUrl}/${encodedName}/${encodeURIComponent(version)}`;
	let response;

	try {
		response = await fetch(url, {
			headers: { accept: "application/json" },
			signal: AbortSignal.timeout(timeoutMs),
		});
	} catch (error) {
		return { state: UNCERTAIN, detail: `request failed: ${error.message}` };
	}

	if (response.status === 404) {
		await discardBody(response);

		return { state: ABSENT, detail: "HTTP 404" };
	}

	if (!response.ok) {
		await discardBody(response);

		return { state: UNCERTAIN, detail: `HTTP ${response.status}` };
	}

	let body;

	try {
		body = await response.json();
	} catch (error) {
		return {
			state: UNCERTAIN,
			detail: `HTTP ${response.status} with invalid JSON: ${error.message}`,
		};
	}

	// The exact endpoint must name the package and version it was asked for. A packument containing
	// the version, or a manifest for another package at the same version, is not evidence.
	if (body?.name === name && body?.version === version) {
		return { state: PRESENT, detail: `HTTP ${response.status}` };
	}

	return {
		state: UNCERTAIN,
		detail: `HTTP ${response.status} did not serve ${name}@${version}`,
	};
}

/** Consumes an unwanted body so the connection can be reused. */
async function discardBody(response) {
	try {
		await response.arrayBuffer();
	} catch {
		// The status is already the useful part of the answer.
	}
}

/** Any exact hit wins; only an unbroken run of 404s means absent. */
function classify(probes) {
	if (probes.some(({ state }) => state === PRESENT)) return PRESENT;
	if (probes.length > 0 && probes.every(({ state }) => state === ABSENT)) {
		return ABSENT;
	}

	return UNCERTAIN;
}

/** Sleeps between read-only probes. */
function delay(milliseconds) {
	return new Promise((resolve) => setTimeout(resolve, milliseconds));
}

/** Caps one request at the time left in the shared registry window. */
function remainingTimeout(deadline) {
	return Math.max(1, Math.min(REQUEST_TIMEOUT_MS, deadline - Date.now()));
}

/** Spaces probes across the window: 5s for a minute, proportionally less for a short test window. */
function probeDelay(config) {
	return Math.min(5_000, Math.max(10, Math.floor(config.probeWindowMs / 10)));
}

/**
 * Probes one package within a wall-clock window.
 *
 * `definite` stops on the first 404, which is what preflight needs. Otherwise every 404 is retried
 * until the window closes, because a successful publish may take time to become visible.
 */
async function poll(
	pkg,
	config,
	{ definite = false, deadline = Date.now() + config.probeWindowMs } = {},
) {
	const probes = [];

	while (probes.length < MAX_PROBES) {
		if (
			probes.length > 0 &&
			deadline - Date.now() < MIN_PROBE_BUDGET_MS
		) {
			break;
		}

		const probe = await probeVersion({
			...pkg,
			registryUrl: config.registryUrl,
			timeoutMs: remainingTimeout(deadline),
		});
		probes.push(probe);

		if (probe.state === PRESENT || (definite && probe.state === ABSENT)) {
			break;
		}

		if (probes.length >= MAX_PROBES) break;

		const wait = Math.min(probeDelay(config), deadline - Date.now());

		if (wait > 0) await delay(wait);
	}

	return {
		state: classify(probes),
		detail: probes.at(-1)?.detail ?? "no probe was attempted",
	};
}

/** The npm executable, overridable so the tests never invoke the real npm. */
function npmCommand() {
	return process.env.NPM_BIN ??
		(process.platform === "win32" ? "npm.cmd" : "npm");
}

/** Builds the child environment that selects token or trusted publishing. */
function npmEnvironment({ authPath, token }) {
	const env = { ...process.env };

	if (authPath === "trusted") {
		// Trusted publishing must not see a token: npm prefers one when it is present, and an empty
		// string still counts as present.
		delete env.NODE_AUTH_TOKEN;

		return env;
	}

	if (authPath !== "token") {
		throw new ReleaseError(
			`unknown AUTH_PATH ${authPath}; expected trusted or token`,
			1,
		);
	}

	if (!token) {
		throw new ReleaseError("AUTH_PATH=token but NPM_TOKEN is empty", 1);
	}

	env.NODE_AUTH_TOKEN = token;

	return env;
}

/** Runs npm with inherited output; the exit code is captured, the log deliberately is not. */
function runNpm(args, { cwd, env }) {
	return new Promise((resolve) => {
		const child = spawn(npmCommand(), args, {
			cwd,
			env,
			stdio: "inherit",
		});

		child.on("error", (error) => {
			console.error(`failed to run npm: ${error.message}`);
			resolve(null);
		});

		child.on("close", (code) => resolve(code));
	});
}

/** Builds the uncertainty failure for one package. */
function uncertainError(pkg, config, phase, probe) {
	return new ReleaseError(
		`npm release state uncertain ${phase}: could not determine whether ${pkg.name}@${pkg.version} is on ${config.registryUrl} within ${config.probeWindowMs}ms (last: ${probe.detail}). An unreadable registry is neither a published package nor a missing one, so the GitHub release stays in draft.`,
		2,
	);
}

/**
 * Publishes one package once when its exact version is absent.
 *
 * The preflight is the only reason to write. After that write, every probe is read-only; a package
 * that never appears fails the run instead of being published a second time.
 */
async function publishIfMissing(pkg, config, env) {
	const before = await poll(pkg, config, { definite: true });

	if (before.state === PRESENT) {
		console.log(
			`${pkg.name}@${pkg.version} is already live; skipping publish`,
		);

		return;
	}

	if (before.state === UNCERTAIN) {
		throw uncertainError(pkg, config, "before publishing", before);
	}

	console.log(
		`publishing ${pkg.name}@${pkg.version} from ./${pkg.directory} (one write attempt)`,
	);

	const exitCode = await runNpm(
		[
			"publish",
			"--provenance",
			"--access",
			"public",
			// The `./` prefix is load-bearing: npm reads a bare `owner/name` argument as a GitHub
			// shorthand and tries to fetch it over SSH instead of publishing the directory.
			`./${pkg.directory}`,
		],
		{ cwd: config.root, env },
	);

	if (exitCode !== 0) {
		console.warn(
			`${pkg.name}: npm exited ${
				exitCode ?? "without a status"
			}; checking the registry instead of trusting the message`,
		);
	}

	const after = await poll(pkg, config);

	if (after.state === PRESENT) {
		console.log(
			`${pkg.name}@${pkg.version} is live; registry evidence confirmed the publish${
				exitCode === 0 ? "" : " despite the npm error"
			}`,
		);

		return;
	}

	if (after.state === UNCERTAIN) {
		throw uncertainError(pkg, config, "after publishing", after);
	}

	const outcome = exitCode === 0
		? "npm exited 0, but the registry never served it"
		: `npm exited ${exitCode ?? "without a status"}`;

	throw new ReleaseError(
		`npm release incomplete: ${pkg.name}@${pkg.version} has no exact registry evidence after one publish attempt (${outcome}; last: ${after.detail}). No second write was attempted in this run; the GitHub release stays in draft and a re-run will skip versions already proven live.`,
		1,
	);
}

/** Verifies every exact version concurrently within one shared wall-clock window. */
async function verifyRelease(packages, config) {
	const deadline = Date.now() + config.probeWindowMs;
	const results = await Promise.all(
		packages.map(async (pkg) => ({
			pkg,
			...(await poll(pkg, config, { deadline })),
		})),
	);
	const missing = results.filter(({ state }) => state === ABSENT);
	const uncertain = results.filter(({ state }) => state === UNCERTAIN);

	for (const { pkg, state } of results) {
		if (state === PRESENT) console.log(`verified ${pkg.name}@${pkg.version}`);
	}

	if (uncertain.length > 0) {
		throw new ReleaseError(
			`npm release state uncertain: could not read exact registry evidence for ${uncertain.length} package(s) on ${config.registryUrl} within ${config.probeWindowMs}ms:\n${
				uncertain
					.map(({ pkg, detail }) => `  - ${pkg.name}@${pkg.version} (last: ${detail})`)
					.join("\n")
			}\nThe GitHub release stays in draft.`,
			2,
		);
	}

	if (missing.length > 0) {
		throw new ReleaseError(
			`npm release incomplete: ${missing.length} package(s) have no exact registry evidence within ${config.probeWindowMs}ms:\n${
				missing
					.map(({ pkg }) => `  - ${pkg.name}@${pkg.version}`)
					.join("\n")
			}\nThe GitHub release stays in draft.`,
			1,
		);
	}

	const { version } = packages[0];

	console.log(
		`npm release verified: all ${packages.length} packages at ${version} are on ${config.registryUrl}`,
	);
}

/** Reads a positive integer setting, so a typo cannot silently become NaN. */
function integerFromEnv(name, fallback, minimum = 1) {
	const raw = process.env[name];

	if (raw === undefined || raw === "") return fallback;

	const value = Number(raw);

	if (!Number.isInteger(value) || value < minimum) {
		throw new ReleaseError(
			`${name} must be an integer >= ${minimum}, got ${JSON.stringify(raw)}`,
			1,
		);
	}

	return value;
}

/** Loads the registry and the wall-clock window that tests shorten. */
function loadConfig() {
	const registryUrl = (process.env.NPM_REGISTRY_URL ||
		process.env.npm_config_registry ||
		DEFAULT_REGISTRY).replace(/\/+$/, "");

	return {
		root: process.cwd(),
		registryUrl,
		// A wall-clock ceiling, not just a retry count: ten sequential reads cannot stretch a
		// hanging registry past this window.
		probeWindowMs: integerFromEnv("NPM_RELEASE_PROBE_WINDOW_MS", 60_000),
		authPath: process.env.AUTH_PATH,
		token: process.env.NPM_TOKEN,
	};
}

/** Parses `publish` or `verify` plus an optional expected version. */
function parseArguments(argv) {
	let command = "verify";
	let version;

	for (let index = 0; index < argv.length; index += 1) {
		const argument = argv[index];

		if (argument === "publish" || argument === "verify") {
			command = argument;
		} else if (argument === "--version") {
			version = argv[index + 1];
			index += 1;

			if (!version) {
				throw new ReleaseError("--version needs a value", 1);
			}
		} else {
			throw new ReleaseError(
				`unknown argument ${JSON.stringify(argument)}`,
				1,
			);
		}
	}

	return { command, version };
}

/** Runs the requested half of the release. */
async function main() {
	const { command, version } = parseArguments(process.argv.slice(2));
	const config = loadConfig();
	const packages = readReleasePackages(config.root, version);

	if (command === "publish") {
		const env = npmEnvironment(config);

		console.log(
			`publishing ${packages.length} npm packages at ${
				packages[0].version
			} to ${config.registryUrl}`,
		);

		for (const pkg of packages) {
			await publishIfMissing(pkg, config, env);
		}
	}

	await verifyRelease(packages, config);
}

const invokedDirectly = process.argv[1] !== undefined &&
	import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href;

if (invokedDirectly) {
	main().catch((error) => {
		if (error instanceof ReleaseError) {
			console.error(`::error::${error.message}`);
			process.exitCode = error.exitCode;

			return;
		}

		console.error(error?.stack ?? String(error));
		process.exitCode = 1;
	});
}
