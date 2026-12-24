//! # Derive::Relay::Record::Table::Fn: Read `Protocol/Relay/Value/MethodTable.ts`'s `MethodTable`, `ScmSurfaces` and
//!
//! ## Contract
//!
//! - `Fn`: Read `Protocol/Relay/Value/MethodTable.ts`'s `MethodTable`, `ScmSurfaces` and
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record::Table`; the parent module owns the shared contract.



/// Read `Protocol/Relay/Value/MethodTable.ts`'s `MethodTable`, `ScmSurfaces` and
/// `AmbiguousNames`.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, the `MethodTable` declaration
/// is missing, a table key or value is not a string literal, a key has no
/// `/`, or a fallback set is not `new Set(["...", ...])`.
pub fn Fn(Text:&str, Path:&str) -> Result<Struct, Vec<String>> {
	crate::Derive::Editor::Parse::Fn::Fn(Text, Path, Extractor { Path })
}

use crate::Derive::Editor::Parse;

use crate::Derive::Relay::Record::Table::Struct;

use crate::Derive::Relay::Record::Table::Extractor::Struct as Extractor;
