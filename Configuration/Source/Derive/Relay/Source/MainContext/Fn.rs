//! # Derive::Relay::Source::MainContext::Fn: Read the `MAIN_CONTEXT_ROWS` shape names and the `MAIN_CONTEXT_METHODS`
//!
//! ## Contract
//!
//! - `Fn`: Read the `MAIN_CONTEXT_ROWS` shape names and the `MAIN_CONTEXT_METHODS`
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Source::MainContext`; the parent module owns the shared contract.

use crate::Derive::Editor::Parse;

use crate::Derive::Relay::Source::MainContext::Struct;


use crate::Derive::Relay::Source::MainContext::Extractor::Struct as Extractor;


/// Read the `MAIN_CONTEXT_ROWS` shape names and the `MAIN_CONTEXT_METHODS`
/// rows of `Generated/MainContext.ts`.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, either array is missing, or a
/// method row has no string `Shape` or `Method`.
pub fn Fn(Text:&str, Path:&str) -> Result<Struct, Vec<String>> {
	crate::Derive::Editor::Parse::Fn::Fn(Text, Path, Extractor { Path })
}
