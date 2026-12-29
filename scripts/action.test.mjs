import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";

const action = fs.readFileSync(new URL("../action.yml", import.meta.url), "utf8");
const script = action.replaceAll("\r\n", "\n").split("\n      run: |\n")[1];
assert.ok(script, "expected a Bash run block in action.yml");
const releases = "https://github.com/ifiokjr/monostyle/releases";
const sha = "c187d45e6ebcd662b0640d60c1f91562e9f190c4";

// Run the composite step with a fake redirect and a no-op binary. Record both
// requests so a pin cannot silently consult latest before downloading.
const stub = `
curl() {
  local url="\${!#}"
  echo "$url" >> "$RUNNER_TEMP/requests"
  if [[ "$url" == "${releases}/latest" ]]; then
    echo "${releases}/tag/v9.8.7"
  else
    echo '#!/bin/sh' > "$RUNNER_TEMP/monostyle"
  fi
}
`;

for (
	const [ref, version, pin] of [
		["v0.3.17", "", "0.3.17"],
		["12.34.56", "", "12.34.56"],
		["v0.3.17", "v1.2.3", "1.2.3"],
		[sha, "1.2.3", "1.2.3"],
		[sha, ""],
		["main", ""],
		["1.2.3-fix", ""],
		["v1.2.3.4", ""],
		["1x.2.3", ""],
	]
) {
	test(`@${ref} version=${version || "(default)"} downloads ${pin || "latest"}`, (t) => {
		const temp = fs.mkdtempSync(path.join(os.tmpdir(), "monostyle-action-"));
		t.after(() => fs.rmSync(temp, { recursive: true, force: true }));

		execFileSync("bash", ["-c", stub + script], {
			env: {
				PATH: process.env.PATH,
				GITHUB_ACTION_REF: ref,
				MONOSTYLE_VERSION: version,
				MONOSTYLE_PATH: ".",
				RUNNER_TEMP: temp,
			},
		});

		const requests = fs.readFileSync(path.join(temp, "requests"), "utf8").trim().split("\n");
		const download = requests.pop();
		assert.deepEqual(requests, pin ? [] : [`${releases}/latest`]);
		assert.equal(path.dirname(download), `${releases}/download/v${pin || "9.8.7"}`);
	});
}
