export type Permission = "none" | "read" | "write" | "admin";

export function resolvePermission(
	role: string,
	owner: string,
	actor: string,
	flags: string[],
): Permission {
	const suspended = flags.includes("suspended");
	const isOwner = actor === owner;

	if (role === "admin") {
		if (suspended) {
			return isOwner ? "write" : "read";
		}

		return isOwner ? "admin" : "write";
	}

	if (role === "member") {
		if (suspended) {
			return "none";
		}

		return isOwner ? "write" : "read";
	}

	return flags.includes("invited") ? "read" : "none";
}
