//! # Derive::Relay::Record::Table::Fn: Read generated `Protocol/Generated/MainThreadProtocol.ts`'s `MainThreadMethodTable`, `MainThreadLegacyWireRows`, `MainThreadSCMSurfaces` and `MainThreadAmbiguousNames`.
//!
//! ## Contract
//!
//! - `Fn`: Read generated `Protocol/Generated/MainThreadProtocol.ts`'s
//!   `MainThreadMethodTable`, `MainThreadLegacyWireRows`,
//!   `MainThreadSCMSurfaces` and `MainThreadAmbiguousNames`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record::Table`; the parent module owns the
//!   shared contract.

/// Read generated `Protocol/Generated/MainThreadProtocol.ts`'s
/// `MainThreadMethodTable`, `MainThreadLegacyWireRows`, `MainThreadSCMSurfaces`
/// and `MainThreadAmbiguousNames`.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, the `MainThreadMethodTable`
/// declaration is missing, a table key or value is not a string literal, a key
/// has no `/`, or a fallback list is not a string-array literal.
pub fn Fn(Text:&str, Path:&str) -> Result<RecordTable, Vec<String>> {

	::DeriveEditor::Editor::Parse::Fn::Fn(Text, Path, Extractor { Path })
}

use crate::{
	Relay::Record::Table::{Extractor::TableExtractorRow as Extractor, RecordTable},
};

use ::DeriveEditor::Editor::Parse;
