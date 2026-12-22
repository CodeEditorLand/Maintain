// TS mirror of `Build::Define::Table` in __SOURCE__ (single source of truth; add entries there, never here).

export type DefineKind = "Dev" | "Build" | "Env";

export const DefineTable: ReadonlyArray<{

	Define: string;

	Env: string;

	Default: string;

	Kind: DefineKind;
}> = [__ROWS__];

/** Resolve the define vocabulary to Rest/Rolldown/Vite `define` values. */
export function ResolveDefines(
	Env: Readonly<Record<string, string | undefined>>,
): Record<string, string> {

	const Raw = Env["__LAND_DEFINES__"];

	if (typeof Raw === "string" && Raw.length > 0) {
		return JSON.parse(Raw) as Record<string, string>;
	}

	return {};
}
