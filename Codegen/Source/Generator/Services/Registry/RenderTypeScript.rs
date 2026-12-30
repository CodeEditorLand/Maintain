//! # Codegen::Generator::Services::Registry::RenderTypeScript: render the Sky TypeScript registry keys/reader and row table
//!
//! ## Contract
//!
//! - `Fn(Rows:&[Row]) -> String`: render the compact deterministic
//!   `Services.Registry.ts` module with the `CelServiceKey` const and union
//!   type and the thin `ReadCelService` getter over
//!   `globalThis.__CEL_SERVICES__` (one typed key or, with no key, the live
//!   services bag for multi-key readiness gates). Constant-only and reader
//!   consumers import this module without evaluating the row table.
//! - `Table(Rows:&[Row]) -> String`: render the deterministic
//!   `Services.Table.ts` row module with `CelServiceEntry`,
//!   `CelServiceRegistry` and `LookupCelService`, importing `CelServiceKey` and
//!   `CelServiceKeyName` from `./Services.Registry.js`.
//! - Deterministic: the same rows yield identical text; no timestamps.
//! - Refers to no ambient `CelServicesProbe` type, so the shared tsrs
//!   single-file gate validates the registry module with `--ignoreConfig`.
//!
//! ## Limits
//!
//! - Does not write the modules; `Run::Fn` owns the writes through
//!   `Codegen::Engine::Emit::Write`, which stamps the provenance banner.

/// Render the compact typed service registry keys and reader as TypeScript.
pub fn Fn(Rows:&[Row]) -> String {
	let mut Out = String::new();

	Out.push_str(
		r#"// Typed service registry projected from Maintain::Codegen::Generator::Services::Record::Manifest by Maintain Codegen Services.
// Consume through CelServiceKey / ReadCelService; CelServiceRegistry and LookupCelService live in Services.Table.ts; do not edit by hand.
//
export const CelServiceKey = {
"#,
	);

	for Row in Rows {
		let _ = write!(Out, "\t{}: {:?},\n", Row.Key, Row.Key);
	}

	Out.push_str(
		r#"} as const;

export type CelServiceKeyName = (typeof CelServiceKey)[keyof typeof CelServiceKey];
//
/** Read the live services bag when no key is supplied. */
export function ReadCelService<Key extends CelServiceKeyName>(Key?: Key, Bag?: any): any {
	if (Key === undefined) return Bag ?? (globalThis as any).__CEL_SERVICES__;
	return Bag?.[Key] ?? (globalThis as any).__CEL_SERVICES__?.[Key];
}
"#,
	);

	Out
}

/// Render the typed service registry row table as TypeScript.
pub fn Table(Rows:&[Row]) -> String {
	let mut Out = String::new();

	Out.push_str(
		r#"// Typed service registry rows projected from Maintain::Codegen::Generator::Services::Record::Manifest by Maintain Codegen Services.
// Consume through CelServiceRegistry / LookupCelService; CelServiceKey and ReadCelService live in Services.Registry.ts; do not edit by hand.
//
import { CelServiceKey, type CelServiceKeyName } from "./Services.Registry.js";

export interface CelServiceEntry {
	readonly Key: CelServiceKeyName;
	readonly ServiceID: string;
	readonly Symbol: string;
	readonly Module: string;
}

export const CelServiceRegistry: readonly CelServiceEntry[] = [
"#,
	);

	for Row in Rows {
		let _ = write!(
			Out,
			"\t{{ Key: CelServiceKey.{}, ServiceID: {:?}, Symbol: {:?}, Module: {:?} }},\n",
			Row.Key, Row.ServiceID, Row.Symbol, Row.Module
		);
	}

	Out.push_str(
		r#"];
//
/** Look up one typed service row by its `__CEL_SERVICES__` bag key; `undefined` for an unknown key. */
export function LookupCelService(Key: CelServiceKeyName): CelServiceEntry | undefined {
	return CelServiceRegistry.find((Each) => Each.Key === Key);
}
"#,
	);

	Out
}

use std::fmt::Write as _;

use super::Row::Struct as Row;
