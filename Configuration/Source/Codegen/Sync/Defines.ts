// TS mirror of `Build::Define::Table` in __SOURCE__ (single source of truth; add entries there, never here).

export type DefineKind = "Dev" | "Build" | "Env";

export const DefineTable: ReadonlyArray<{
	Define: string;

	Env: string;

	Default: string;

	Kind: DefineKind;
}> = [__ROWS__];

/** One development build stamp per process, used when no Increment is supplied. */
const DevelopmentStamp = Date.now().toString(36);

/** Resolve the define vocabulary to Rest/Rolldown/Vite `define` values. */
export function ResolveDefines(
	Env: Readonly<Record<string, string | undefined>>,
): Record<string, string> {
	const Out: Record<string, string> = {};

	for (const Row of DefineTable) {
		const Value = Env[Row.Env];

		if (Row.Kind === "Dev") {
			Out[Row.Define] = JSON.stringify(
				Value !== "production" || Env["TAURI_ENV_DEBUG"] === "true",
			);
		} else if (Row.Kind === "Build") {
			const Increment =
				Env["Increment"] ??
				(Value === "production" ? "Unversioned" : DevelopmentStamp);

			Out[Row.Define] = JSON.stringify(
				`${Value === "production" ? "PRODUCTION" : "DEVELOPMENT"}-${Increment}`,
			);
		} else {
			Out[Row.Define] = JSON.stringify(Value ?? Row.Default);
		}
	}

	return Out;
}
