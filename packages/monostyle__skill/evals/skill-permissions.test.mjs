import assert from "node:assert/strict";
import test from "node:test";

import { resolvePermission as flattened } from "./cases/reader-load-nesting/expected.ts";
import { resolvePermission as original } from "./cases/reader-load-nesting/input.ts";

for (const role of ["admin", "member", "guest", "unknown"]) {
	for (const actor of ["owner", "other"]) {
		for (const flags of [[], ["suspended"], ["invited"], ["suspended", "invited"]]) {
			test(`${role} as ${actor} with ${flags.join(" + ") || "no flags"}`, () => {
				const expected = original(role, "owner", actor, flags);

				assert.equal(flattened(role, "owner", actor, flags), expected);
			});
		}
	}
}
