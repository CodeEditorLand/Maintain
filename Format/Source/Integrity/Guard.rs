//! # Format::Integrity::Guard: refuse a rewrite that damages the file.
//!
//! ## Contract
//!
//! - `Fn(Path, Before, After) -> Result<(), String>`: refuse a rewrite when the
//!   after text fails the parser-backed structural check for its language, when
//!   it carries a suspicious appended closing-token tail, or when it drops more
//!   than the bounded `Drop_Budget` lines relative to the before text.
//! - `MUST` refuse an unparseable, truncated or rebalanced output; `MUST NOT`
//!   append closing tokens or otherwise repair a source.
//! - Only `.rs` (Rust) and `.ts`/`.tsx`/`.mts`/`.cts`/`.js`/`.jsx`/`.mjs`/
//!   `.cjs` (TypeScript/JavaScript) are parsed; other files are guarded by the
//!   line-drop threshold only.
//!
//! ## Limits
//!
//! - Reads the whole before and after text; formatting passes are bounded by
//!   the file sizes the Format walk already reads whole.
//! - The bounded line-drop threshold is deliberately small for the native
//!   rules (they never legally drop code lines); large legitimate collapses are
//!   the external formatters' business and are checked structurally instead.
//! - One leaf of `Format::Integrity`; the parent module owns the shared
//!   contract.

/// Maximum lines a native rewrite may drop without being refused.
const Drop_Budget: usize = 8;

/// Refuse a rewrite that damages the file.
///
/// # Errors
///
/// Returns a message naming the file and the structural or line-drop violation
/// when the after text must not be written.
pub fn Fn(Path: &std::path::Path, Before: &str, After: &str) -> Result<(), String> {
	let Label = Path.display().to_string();

	match Language(Path) {
		Some(true) => crate::Integrity::Check::Rust::Fn(&Label, After)?,

		Some(false) => crate::Integrity::Check::TypeScript::Fn(&Label, After)?,

		None => {},
	}

	let Before_Lines = Before.lines().count();

	let After_Lines = After.lines().count();

	let Dropped = Before_Lines.saturating_sub(After_Lines);

	if Dropped > Drop_Budget {
		return Err(format!(
			"{Label}: formatter output dropped {Dropped} line(s) beyond the {Drop_Budget}-line bounded threshold without a parse-valid reason; refusing to rewrite"
		));
	}

	Ok(())
}

/// Whether the path names Rust (`Some(true)`) or TypeScript/JavaScript
/// (`Some(false)`), or neither (`None`).
fn Language(Path: &std::path::Path) -> Option<bool> {
	let Extension = Path
		.extension()
		.and_then(|Each| Each.to_str())
		.map(str::to_ascii_lowercase)?;

	match Extension.as_str() {
		"rs" => Some(true),

		"ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs" => {
			Some(false)
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn RefusesTruncatedOutputAndLargeLineDrop() {
		let Path = std::path::Path::new("Sample.rs");

		assert!(
			Fn(Path, "pub fn F() {\n\tlet A = 1;\n}\n", "pub fn F() {\n")
				.is_err(),
			"a truncated rewrite is refused"
		);

		assert!(
			Fn(Path, "pub fn F() {\n}\n", "pub fn F() {\n}\n}\n").is_err(),
			"an appended closing-token tail is refused"
		);

		let Long = "pub fn F() {\n\t1\n}\n".repeat(16);

		assert!(
			Fn(Path, &Long, "pub fn F() {\n}\n").is_err(),
			"a rewrite dropping more than the bounded threshold is refused"
		);

		assert!(
			Fn(Path, "pub fn F() {\n\t1\n}\n", "pub fn F() {\n\t1\n}\n")
				.is_ok(),
			"a small parse-valid rewrite is accepted"
		);
	}
}
