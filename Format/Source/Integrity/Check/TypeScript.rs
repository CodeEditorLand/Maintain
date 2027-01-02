//! # Format::Integrity::Check::TypeScript: parse one TypeScript/JavaScript source and refuse structural damage.
//!
//! ## Contract
//!
//! - `Fn(Label, Text) -> Result<(), String>`: parse TypeScript/JavaScript
//!   through the shared OXC boundary `Syntactic::TypeScript::Parse::File::Fn`,
//!   project every diagnostic through `Parse::Diagnostics::Fn` and refuse a
//!   parser error or a suspicious appended closing-token tail.
//!
//! ## Limits
//!
//! - One leaf of `Format::Integrity::Check`; the parent module owns the shared
//!   contract.

/// Parse one TypeScript/JavaScript source and refuse structural damage.
///
/// # Errors
///
/// Returns a parser error for truncated, unterminated or unexpected-EOF
/// TypeScript/JavaScript, or a suspicious appended closing-token tail.
pub fn Fn(Label: &str, Text: &str) -> Result<(), String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, Label);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"{Label}: TypeScript/JavaScript does not parse: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	crate::Integrity::Tail::Fn(Text).map_err(|Why| format!("{Label}: {Why}"))
}
