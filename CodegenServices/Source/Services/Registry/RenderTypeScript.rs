//! # CodegenServices::Services::Registry::RenderTypeScript: render the Sky TypeScript registry keys/reader and row table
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
//!   `CelServiceKeyName` from `./Services.Registry.js`. The rows are packed
//!   into one shared string pool and numeric columns, and `LookupCelService`
//!   binary-searches the key-sorted `CelServiceOrder` index.
//! - Deterministic: the same rows yield identical text; no timestamps.
//! - Refers to no ambient `CelServicesProbe` type, so the shared tsrs
//!   single-file gate validates the registry module with `--ignoreConfig`.
//!
//! ## Limits
//!
//! - Does not write the modules; `Run::Fn` owns the writes through
//!   `Generator::Codegen::Engine::Emit::Write`, which stamps the provenance
//!   banner.

/// Render the compact typed service registry keys and reader as TypeScript.
pub fn Fn(Rows: &[Row]) -> String {
	let mut Out = String::new();

	Out.push_str(
		r#"// Typed service registry projected from CodegenServices::Services::Record::Manifest by Maintain Codegen Services.
// Consume through CelServiceKey / ReadCelService; CelServiceRegistry and LookupCelService live in Services.Table.ts; do not edit by hand.
//
const CelServiceKeyNames = [
"#,
	);

	for Row in Rows {
		let _ = writeln!(Out, "\t{:?},", Row.Key);
	}

	Out.push_str(
		r#"] as const;

export const CelServiceKey = Object.fromEntries(
	CelServiceKeyNames.map((Key): [typeof Key, typeof Key] => [Key, Key]),
) as { readonly [Key in (typeof CelServiceKeyNames)[number]]: Key };

export type CelServiceKeyName = (typeof CelServiceKey)[keyof typeof CelServiceKey];
//
/** Read the live services bag when no key is supplied. */
export function ReadCelService<Key extends CelServiceKeyName>(Key?: Key, Bag?: any): any {
	if (Key === undefined) return Bag ?? (globalThis as any).__CEL_SERVICES__;
	return Bag?.[Key] ?? (globalThis as any).__CEL_SERVICES__?.[Key];
}
/** Typed service-value lookup: same bag read as `ReadCelService`, typed at the call site by the workbench service interface. */
export function ReadCelServiceValue<Value = unknown>(Key: CelServiceKeyName, Bag?: any): Value | undefined {
	return ReadCelService(Key, Bag) as Value | undefined;
}
"#,
	);

	Out
}

/// Render the typed service registry row table as TypeScript.
pub fn Table(Rows: &[Row]) -> String {
	let mut Out = String::new();

	Out.push_str(
		r#"// Typed service registry rows projected from CodegenServices::Services::Record::Manifest by Maintain Codegen Services.
// Consume through CelServiceRegistry / LookupCelService; CelServiceKey and ReadCelService live in Services.Registry.ts; do not edit by hand.
//
import { CelServiceKey, type CelServiceKeyName } from "./Services.Registry.js";

export interface CelServiceEntry {
	readonly Key: CelServiceKeyName;
	readonly ServiceID: string;
	readonly Symbol: string;
	readonly Module: string;
}

"#,
	);

	let mut Pool: Vec<&str> = Vec::new();

	let mut ServiceIDs: Vec<u16> = Vec::new();

	let mut Symbols: Vec<u16> = Vec::new();

	let mut Modules: Vec<u16> = Vec::new();

	for Row in Rows {
		ServiceIDs.push(Intern(&mut Pool, &Row.ServiceID));

		Symbols.push(Intern(&mut Pool, &Row.Symbol));

		Modules.push(Intern(&mut Pool, &Row.Module));
	}

	Out.push_str("const CelServiceStrings = [\n");

	for Value in &Pool {
		let _ = writeln!(Out, "\t{:?},", Value);
	}

	Out.push_str("] as const;\n\n");

	Out.push_str("const CelServiceColumns: readonly (readonly [CelServiceKeyName, number, number, number])[] = [\n");

	for (Index, Row) in Rows.iter().enumerate() {
		let _ = write!(
			Out,
			"\t[CelServiceKey.{}, {}, {}, {}],\n",
			Row.Key, ServiceIDs[Index], Symbols[Index], Modules[Index]
		);
	}

	Out.push_str(
		r#"];

export const CelServiceRegistry: readonly CelServiceEntry[] = CelServiceColumns.map(([Key, ServiceID, Symbol, Module]) => ({
	Key,
	ServiceID: CelServiceStrings[ServiceID]!,
	Symbol: CelServiceStrings[Symbol]!,
	Module: CelServiceStrings[Module]!,
}));

"#,
	);

	let mut Order: Vec<usize> = (0..Rows.len()).collect();

	Order.sort_by(|Left, Right| Rows[*Left].Key.cmp(&Rows[*Right].Key));

	Out.push_str("const CelServiceOrder: readonly number[] = [\n");

	for Index in &Order {
		let _ = writeln!(Out, "\t{Index},");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		r#"//
/** Look up one typed service row by its `__CEL_SERVICES__` bag key; `undefined` for an unknown key. */
export function LookupCelService(Key: CelServiceKeyName): CelServiceEntry | undefined {
	let Low = 0;
	let High = CelServiceOrder.length - 1;
	while (Low <= High) {
		const Middle = (Low + High) >>> 1;
		const Row = CelServiceRegistry[CelServiceOrder[Middle]!]!;
		if (Row.Key === Key) return Row;
		if (Row.Key < Key) Low = Middle + 1;
		else High = Middle - 1;
	}
	return undefined;
}
"#,
	);

	Out
}

/// Intern one string into the shared pool and return its `u16` index.
fn Intern<'a>(Pool: &mut Vec<&'a str>, Value: &'a str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| *Each == Value) {
		return Index as u16;
	}

	Pool.push(Value);

	(Pool.len() - 1) as u16
}

use std::fmt::Write as _;

use super::Row::RegistryRowRow as Row;
