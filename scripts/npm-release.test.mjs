#!/usr/bin/env node
// Exercises the npm release verifier against a local registry fixture and a fake npm executable.
//
// Every case is a failure the release workflow has hit or must survive: a transparency-log error for
// a package that never landed, an accepted upload that never becomes visible, a partial re-run, and
// a registry that cannot answer. The fake npm is a fixture, so no test publishes anything.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import process from "node:process";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { RELEASE_PACKAGES } from "./npm-release.mjs";

const SCRIPT_PATH = fileURLToPath(new URL("./npm-release.mjs", import.meta.url));
const VERSION = "0.3.28";
const PREVIOUS_VERSION = "0.3.27";

/** A fake npm that logs its invocation, fails on request, and records a publish in the fixture. */
const FAKE_NPM = `#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";

const args = process.argv.slice(2);
const directory = args.at(-1).replace(/^\\.\\//, "");
const manifest = JSON.parse(fs.readFileSync(path.join(directory, "package.json"), "utf8"));

fs.appendFileSync(
	process.env.FAKE_NPM_LOG,
	JSON.stringify({ name: manifest.name, version: manifest.version, args }) + "\\n",
);

if (process.env.FAKE_NPM_FAIL_PACKAGE === manifest.name) {
	console.error("npm error code E422");
	console.error(
		"npm error 422 Unprocessable Entity - PUT https://registry.npmjs.org/ - an equivalent entry already exists in the transparency log",
	);
	process.exit(1);
}

await fetch(process.env.NPM_REGISTRY_URL + "/__fixture/publish", {
	method: "POST",
	headers: { "content-type": "application/json" },
	body: JSON.stringify({
		name: manifest.name,
		version: manifest.version,
		evidenceDelay: Number(process.env.FAKE_NPM_EVIDENCE_DELAY ?? 0),
	}),
});

if (process.env.FAKE_NPM_OUTAGE_AFTER_PUBLISH === "1") {
	await fetch(process.env.NPM_REGISTRY_URL + "/__fixture/outage", { method: "POST" });
}
`;

/** Writes a throwaway project with the ten manifests and the fake npm. */
function createProject() {
	const root = fs.mkdtempSync(
		path.join(os.tmpdir(), "monostyle-npm-release-"),
	);

	for (const { name, directory } of RELEASE_PACKAGES) {
		const packageDirectory = path.join(root, directory);
		fs.mkdirSync(packageDirectory, { recursive: true });
		fs.writeFileSync(
			path.join(packageDirectory, "package.json"),
			JSON.stringify({ name, version: VERSION }, null, "\t") + "\n",
		);
	}

	const fakeNpm = path.join(root, "fake-npm.mjs");
	fs.writeFileSync(fakeNpm, FAKE_NPM);
	fs.chmodSync(fakeNpm, 0o755);

	return { root, fakeNpm, log: path.join(root, "npm.log") };
}

/**
 * A local registry stand-in.
 *
 * `evidenceDelay` hides a published version for a bounded number of probes to model replication lag.
 * `ignorePublish` accepts the fixture's publish but never records it, which models an upload the
 * registry accepted but never served. `wrongNameFor` returns a wrong package at the right version.
 */
async function startRegistry({
	published = [],
	failFirstProbes = 0,
	stallProbes = false,
	ignorePublish = false,
	wrongNameFor = null,
} = {}) {
	const state = {
		published: new Set(published),
		delays: new Map(),
		probes: 0,
		failFirstProbes,
		stallProbes,
		ignorePublish,
		wrongNameFor,
		unavailable: false,
		requests: [],
	};

	const server = http.createServer(async (request, response) => {
		const url = new URL(request.url, "http://127.0.0.1");
		state.requests.push(`${request.method} ${url.pathname}`);

		if (request.method === "POST" && url.pathname === "/__fixture/publish") {
			let body = "";

			for await (const chunk of request) body += chunk;

			const { name, version, evidenceDelay = 0 } = JSON.parse(body);

			if (!state.ignorePublish) {
				state.published.add(`${name}@${version}`);

				if (evidenceDelay > 0) state.delays.set(`${name}@${version}`, evidenceDelay);
			}

			response.writeHead(204).end();

			return;
		}

		if (request.method === "POST" && url.pathname === "/__fixture/outage") {
			state.unavailable = true;
			response.writeHead(204).end();

			return;
		}

		state.probes += 1;

		if (state.stallProbes) {
			// Never answer. The client must abort on its own wall-clock window instead of waiting
			// for the request timeout to expire once per package.
			return;
		}

		if (state.unavailable || state.probes <= state.failFirstProbes) {
			response
				.writeHead(503, { "content-type": "application/json" })
				.end(JSON.stringify({ error: "service unavailable" }));

			return;
		}

		const segments = url.pathname.split("/").filter(Boolean);

		if (segments.length !== 2) {
			response.writeHead(404).end(JSON.stringify({ error: "Not found" }));

			return;
		}

		const name = decodeURIComponent(segments[0]);
		const version = decodeURIComponent(segments[1]);
		const key = `${name}@${version}`;
		const remainingDelay = state.delays.get(key) ?? 0;

		if (remainingDelay > 0) {
			state.delays.set(key, remainingDelay - 1);
			response.writeHead(404).end(JSON.stringify({ error: "Not found" }));

			return;
		}

		if (!state.published.has(key)) {
			response.writeHead(404).end(JSON.stringify({ error: "Not found" }));

			return;
		}

		if (state.wrongNameFor === name) {
			// Same version, wrong package name, and a packument-style versions map that used to be
			// accepted. The exact endpoint must reject all of it.
			response
				.writeHead(200, { "content-type": "application/json" })
				.end(
					JSON.stringify({
						name: "@monostyle-rs/cli-wrong",
						version,
						versions: { [version]: { name: "@monostyle-rs/cli-wrong", version } },
					}),
				);

			return;
		}

		response
			.writeHead(200, { "content-type": "application/json" })
			.end(JSON.stringify({ name, version }));
	});

	await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));

	const { port } = server.address();

	return {
		state,
		url: `http://127.0.0.1:${port}`,
		close: () =>
			new Promise((resolve) => {
				// A stalled request is intentionally left unanswered; the client aborts it, and this
				// drops any connection that is still open so the test process can exit.
				server.closeAllConnections();
				server.close(resolve);
			}),
	};
}

/** Runs the release CLI against the fixture. */
function runScript({ project, registryUrl, args = ["publish", "--version", VERSION], env = {} }) {
	const childEnvironment = { ...process.env };

	for (
		const variable of [
			"AUTH_PATH",
			"NPM_TOKEN",
			"NPM_REGISTRY_URL",
			"npm_config_registry",
			"NPM_RELEASE_PROBE_WINDOW_MS",
			"FAKE_NPM_FAIL_PACKAGE",
			"FAKE_NPM_EVIDENCE_DELAY",
			"FAKE_NPM_OUTAGE_AFTER_PUBLISH",
		]
	) {
		delete childEnvironment[variable];
	}

	fs.rmSync(project.log, { force: true });

	return new Promise((resolve) => {
		const child = spawn(process.execPath, [SCRIPT_PATH, ...args], {
			cwd: project.root,
			env: {
				...childEnvironment,
				AUTH_PATH: "token",
				NPM_TOKEN: "fixture-token",
				NPM_BIN: project.fakeNpm,
				NPM_REGISTRY_URL: registryUrl,
				NPM_RELEASE_PROBE_WINDOW_MS: "300",
				FAKE_NPM_LOG: project.log,
				...env,
			},
		});
		let stdout = "";
		let stderr = "";

		child.stdout.on("data", (chunk) => {
			stdout += chunk;
		});
		child.stderr.on("data", (chunk) => {
			stderr += chunk;
		});
		child.on("close", (code) => {
			const invocations = fs.existsSync(project.log)
				? fs.readFileSync(project.log, "utf8").trim().split("\n").filter(Boolean).map(
					(line) => JSON.parse(line),
				)
				: [];

			resolve({ code, stdout, stderr, invocations });
		});
	});
}

const packageNames = RELEASE_PACKAGES.map(({ name }) => name);

test("fails when npm reports a transparency-log entry but the exact package is absent", async () => {
	const project = createProject();
	// The previous version is live, so a package-level lookup would call this published. Only the
	// exact 0.3.28 version endpoint distinguishes the missing release.
	const registry = await startRegistry({
		published: packageNames.map((name) => `${name}@${PREVIOUS_VERSION}`),
	});

	try {
		const result = await runScript({
			project,
			registryUrl: registry.url,
			env: {
				FAKE_NPM_FAIL_PACKAGE: "@monostyle-rs/cli-darwin-x64",
				NPM_RELEASE_PROBE_WINDOW_MS: "400",
			},
		});

		assert.equal(result.code, 1);
		assert.match(result.stderr, /an equivalent entry already exists in the transparency log/);
		assert.match(
			result.stderr,
			/@monostyle-rs\/cli-darwin-x64@0\.3\.28 has no exact registry evidence after one publish attempt/,
		);
		assert.match(result.stderr, /No second write was attempted/);
		assert.deepEqual(
			result.invocations.map(({ name }) => name),
			[
				"@monostyle-rs/cli-darwin-arm64",
				"@monostyle-rs/cli-darwin-x64",
			],
		);
		assert.ok(registry.state.published.has("@monostyle-rs/cli-darwin-arm64@0.3.28"));
		assert.ok(!registry.state.published.has("@monostyle-rs/cli-darwin-x64@0.3.28"));
	} finally {
		await registry.close();
		fs.rmSync(project.root, { recursive: true, force: true });
	}
});

test("fails after one write when an accepted upload never becomes visible", async () => {
	const project = createProject();
	const registry = await startRegistry({ ignorePublish: true });

	try {
		const result = await runScript({
			project,
			registryUrl: registry.url,
			env: { NPM_RELEASE_PROBE_WINDOW_MS: "400" },
		});

		assert.equal(result.code, 1);
		assert.match(
			result.stderr,
			/npm exited 0, but the registry never served it/,
		);
		assert.match(result.stderr, /No second write was attempted/);
		// The observed regression: exit 0 plus delayed visibility led to a second npm publish.
		assert.equal(result.invocations.length, 1);
		assert.equal(result.invocations[0].name, "@monostyle-rs/cli-darwin-arm64");
		assert.equal(registry.state.published.size, 0);
	} finally {
		await registry.close();
		fs.rmSync(project.root, { recursive: true, force: true });
	}
});

test("publishes all ten packages in dependency order and waits for registry evidence", async () => {
	const project = createProject();
	const registry = await startRegistry();

	try {
		const result = await runScript({
			project,
			registryUrl: registry.url,
			// Each version becomes visible only after two 404s, so every publish must use the bounded
			// post-publish wait instead of failing on the first read.
			env: {
				FAKE_NPM_EVIDENCE_DELAY: "2",
				NPM_RELEASE_PROBE_WINDOW_MS: "500",
			},
		});

		assert.equal(result.code, 0, result.stderr);
		assert.match(
			result.stdout,
			/npm release verified: all 10 packages at 0\.3\.28 are on http:\/\/127\.0\.0\.1:\d+/,
		);
		assert.deepEqual(result.invocations.map(({ name }) => name), packageNames);
		assert.deepEqual(
			result.invocations.map(({ args }) => args.at(-1)),
			RELEASE_PACKAGES.map(({ directory }) => `./${directory}`),
		);

		for (const { args } of result.invocations) {
			assert.deepEqual(args.slice(0, 4), [
				"publish",
				"--provenance",
				"--access",
				"public",
			]);
		}

		for (const name of packageNames) {
			assert.ok(registry.state.published.has(`${name}@${VERSION}`), `${name} was not published`);
		}
	} finally {
		await registry.close();
		fs.rmSync(project.root, { recursive: true, force: true });
	}
});

test("skips versions already live on a partial re-run", async () => {
	const project = createProject();
	const alreadyLive = packageNames.slice(0, 4);
	const registry = await startRegistry({
		published: alreadyLive.map((name) => `${name}@${VERSION}`),
	});

	try {
		const result = await runScript({ project, registryUrl: registry.url });

		assert.equal(result.code, 0, result.stderr);
		assert.deepEqual(
			result.invocations.map(({ name }) => name),
			packageNames.slice(4),
		);
		assert.equal(
			(result.stdout.match(/already live; skipping publish/g) ?? []).length,
			4,
		);

		for (const name of packageNames) {
			assert.ok(registry.state.published.has(`${name}@${VERSION}`), `${name} is not live`);
		}
	} finally {
		await registry.close();
		fs.rmSync(project.root, { recursive: true, force: true });
	}
});

test("fails as uncertain without publishing when the registry is unreadable", async () => {
	const project = createProject();
	const registry = await startRegistry();
	const startedAt = Date.now();

	registry.state.unavailable = true;

	try {
		const result = await runScript({
			project,
			registryUrl: registry.url,
			env: { NPM_RELEASE_PROBE_WINDOW_MS: "400" },
		});

		assert.equal(result.code, 2);
		assert.match(result.stderr, /npm release state uncertain before publishing/);
		assert.match(
			result.stderr,
			/could not determine whether @monostyle-rs\/cli-darwin-arm64@0\.3\.28 is on http/,
		);
		assert.match(
			result.stderr,
			/An unreadable registry is neither a published package nor a missing one/,
		);
		assert.equal(result.invocations.length, 0);
		assert.ok(registry.state.probes > 0);
		assert.ok(Date.now() - startedAt < 3000);
	} finally {
		await registry.close();
		fs.rmSync(project.root, { recursive: true, force: true });
	}
});

test("fails as uncertain when the registry goes down after a successful publish", async () => {
	const project = createProject();
	const registry = await startRegistry();

	try {
		const result = await runScript({
			project,
			registryUrl: registry.url,
			env: {
				FAKE_NPM_OUTAGE_AFTER_PUBLISH: "1",
				NPM_RELEASE_PROBE_WINDOW_MS: "400",
			},
		});

		assert.equal(result.code, 2);
		assert.match(result.stderr, /npm release state uncertain after publishing/);
		assert.match(
			result.stderr,
			/could not determine whether @monostyle-rs\/cli-darwin-arm64@0\.3\.28 is on http/,
		);
		assert.equal(result.invocations.length, 1);
		assert.equal(result.invocations[0].name, "@monostyle-rs/cli-darwin-arm64");
	} finally {
		await registry.close();
		fs.rmSync(project.root, { recursive: true, force: true });
	}
});

test("bounds a hanging registry to one wall-clock window", async () => {
	const project = createProject();
	const registry = await startRegistry({
		published: packageNames.map((name) => `${name}@${VERSION}`),
		stallProbes: true,
	});
	const startedAt = Date.now();

	try {
		const result = await runScript({
			project,
			registryUrl: registry.url,
			args: ["verify", "--version", VERSION],
			env: { NPM_RELEASE_PROBE_WINDOW_MS: "150" },
		});
		const elapsed = Date.now() - startedAt;

		assert.equal(result.code, 2);
		assert.match(result.stderr, /within 150ms/);
		// A per-request timeout alone would take ten times the request timeout. The shared window
		// has to stop the run instead.
		assert.ok(elapsed < 3000, `verification took ${elapsed}ms`);
	} finally {
		await registry.close();
		fs.rmSync(project.root, { recursive: true, force: true });
	}
});

test("refuses a version the manifests do not declare", async () => {
	const project = createProject();

	try {
		const result = await runScript({
			project,
			registryUrl: "http://127.0.0.1:9",
			args: ["verify", "--version", PREVIOUS_VERSION],
		});

		assert.equal(result.code, 1);
		assert.match(
			result.stderr,
			/release manifests are at 0\.3\.28, the tag says 0\.3\.27/,
		);
		assert.equal(result.invocations.length, 0);
	} finally {
		fs.rmSync(project.root, { recursive: true, force: true });
	}
});

test("rejects a 200 response for another package at the same version", async () => {
	const project = createProject();
	const registry = await startRegistry({
		published: packageNames.map((name) => `${name}@${VERSION}`),
		wrongNameFor: "@monostyle-rs/cli-darwin-x64",
	});

	try {
		const result = await runScript({
			project,
			registryUrl: registry.url,
			args: ["verify", "--version", VERSION],
			env: { NPM_RELEASE_PROBE_WINDOW_MS: "400" },
		});

		assert.equal(result.code, 2);
		assert.match(result.stderr, /npm release state uncertain/);
		assert.match(
			result.stderr,
			/did not serve @monostyle-rs\/cli-darwin-x64@0\.3\.28/,
		);
		assert.doesNotMatch(
			result.stdout,
			/verified @monostyle-rs\/cli-darwin-x64@0\.3\.28/,
		);
	} finally {
		await registry.close();
		fs.rmSync(project.root, { recursive: true, force: true });
	}
});

test("retries an uncertain read within the bounded window and then verifies", async () => {
	const project = createProject();
	const registry = await startRegistry({
		published: packageNames.map((name) => `${name}@${VERSION}`),
		failFirstProbes: 2,
	});

	try {
		const result = await runScript({
			project,
			registryUrl: registry.url,
			args: ["verify", "--version", VERSION],
			env: { NPM_RELEASE_PROBE_WINDOW_MS: "500" },
		});

		assert.equal(result.code, 0, result.stderr);
		assert.match(result.stdout, /npm release verified: all 10 packages at 0\.3\.28/);
		assert.equal(result.invocations.length, 0);
		// Two failed reads plus one successful read per package.
		assert.equal(registry.state.probes, 12);
	} finally {
		await registry.close();
		fs.rmSync(project.root, { recursive: true, force: true });
	}
});
