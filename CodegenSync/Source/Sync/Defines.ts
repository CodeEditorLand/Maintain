// TS mirror of `Build::Define::Table` in __SOURCE__ (single source of truth; add entries there, never here).

import {
	DecodeBoundaryJSON,
	FailBoundary,
} from "@codeeditorland/common/Target/Function/Boundary.js";

import { SystemClock } from "@codeeditorland/common/Target/Function/Clock.js";

export type DefineKind = "Dev" | "Build" | "Env";

export const DefineTable: ReadonlyArray<{
	Define: string;

	Env: string;

	Default: string;

	Kind: DefineKind;
}> = [];

/** Resolve the define vocabulary to Rest/Rolldown/Vite `define` values. */
export function ResolveDefines(
	Env: Readonly<Record<string, string | undefined>>,
): Record<string, string> {
	const Raw = Env["__LAND_DEFINES__"];

	if (typeof Raw === "string" && Raw.length > 0) {
		const Decoded = DecodeBoundaryJSON(Raw);

		if (!Decoded.Accept) {
			return FailBoundary(
				Decoded.Diagnostic.Body.Path,

				Decoded.Diagnostic.Body.Message,

				Decoded.Diagnostic.Body.Code,
			);
		}

		return Decoded.Value as Record<string, string>;
	}

	// No provider map (a direct `astro build`, a standalone script, vitest):
	// derive the same literals `Common::Build::Define::Resolve::Fn` emits, from
	// the table above and the environment, so every bundler still receives the
	// complete vocabulary. `__DEV__`, `__TRACK_DISPOSABLES__` and
	// `__INCREMENT__` mirror `Build::Dev::Provider::Resolve::Fn`,
	// `Build::Dev::Tracking::Track::Fn` and `Build::Increment::Resolve::Fn`.
	const Dev = ((): boolean => {
		const Provided = Env["__DEV__"]?.trim();

		if (Provided === "true") return true;

		if (Provided === "false") return false;

		return (
			Env["NODE_ENV"] !== "production" ||
			Env["TAURI_ENV_DEBUG"] === "true"
		);
	})();

	const Increment = ((): string => {
		const Resolved = Env["__INCREMENT__"]?.trim();

		if (Resolved) return Resolved;

		const Production = Env["NODE_ENV"] === "production";

		const Supplied = Env["Increment"]?.trim();

		const ID =
			Supplied && Supplied.length > 0
				? Supplied
				: Production
					? "Unversioned"
					: String(SystemClock.WallMillis());

		return `${Production ? "PRODUCTION" : "DEVELOPMENT"}-${ID}`;
	})();

	const Out: Record<string, string> = {};

	for (const Row of DefineTable) {
		if (Row.Kind === "Dev") {
			if (Row.Define === "__DEV__") {
				Out[Row.Define] = String(Dev);
			} else if (Row.Define === "__TRACK_DISPOSABLES__") {
				const Provided = Env["__TRACK_DISPOSABLES__"]?.trim();

				Out[Row.Define] = String(
					Provided === "true"
						? true
						: Provided === "false"
							? false
							: Dev,
				);
			}

			continue;
		}

		if (Row.Kind === "Build") {
			Out[Row.Define] = JSON.stringify(Increment);

			continue;
		}

		Out[Row.Define] = JSON.stringify(Env[Row.Env] ?? Row.Default);
	}

	return Out;
}
