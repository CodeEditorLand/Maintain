//! # Derive::Relay::Source::MainContext::Fn: Project the generated `MainThreadProtocol.ts` table into the method index
//!
//! ## Contract
//!
//! - `Fn(Text, Path) -> Result<Struct, Vec<String>>`: reads the generated
//!   `MainThreadProtocol.ts` through `Derive::Relay::Record::Table` and
//!   projects every non-legacy `MainThreadMethodTable` row into `Shape ->
//!   {Method}` and the method-row count. The explicit
//!   `MainThreadLegacyWireRows` rows are fallback policy, not declared protocol
//!   methods, and are excluded.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Source::MainContext`; the parent module owns
//!   the shared contract.

/// Project the generated `MainThreadProtocol.ts` table into `Shape -> {Method}`
/// and the declared method-row count (565 at HEAD).
///
/// # Errors
///
/// Returns the `Record::Table` parse errors when `Text` does not parse or the
/// generated table declarations are missing or malformed.
pub fn Fn(Text: &str, Path: &str) -> Result<SourceMainContext, Vec<String>> {
	let Table = crate::Relay::Record::Table::Fn::Fn(Text, Path)?;

	let mut Shapes: BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	let mut Methods = 0usize;

	for Entry in &Table.Entry {
		if Table.Legacy.contains_key(&Entry.Key) {
			continue;
		}

		Shapes
			.entry(Entry.Shape.clone())
			.or_default()
			.insert(Entry.Method.clone());

		Methods += 1;
	}

	Ok(SourceMainContext { Methods, Shapes })
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Relay::Source::MainContext::SourceMainContext;
