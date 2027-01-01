//! # DeriveFactKeys::FactKeys::Render: render the generated key module
//!
//! ## Contract
//!
//! - `Fn(SCM, Language) -> String`: render one Rust module with the generated
//!   banner, `SCMMethods::Const` and `LanguageFeatureChannels::Const`, using
//!   the established layout (tabs, one row per line, trailing newline).
//! - `MUST` take the static module header and block scaffolding from the real
//!   `Render/*.template` assets through `::Generator::Render::Template::Fill`.
//! - An empty table renders `pub const Const:&[&str] = &[];`.
//!
//! ## Limits
//!
//! - Pure text projection; no input is re-read or validated here.

/// Render the complete generated Rust module.
pub fn Fn(SCM:&[String], Language:&[String]) -> String {

	let mut Out = String::new();

	Out.push_str(include_str!("Render/Head.template"));

	Out.push_str(&RenderBlock(
		"SCMMethods",

		"Bare MainThread SCM method names normalised to the `$scm:` wire family.",

		SCM,
	));

	Out.push_str("\n\n");

	Out.push_str(&RenderBlock(
		"LanguageFeatureChannels",

		"Channels owned by the language-feature bridge.",

		Language,
	));

	Out.push('\n');

	Out
}

/// Render one `pub mod Name { pub const Const:&[&str] = &[...]; }` block.
fn RenderBlock(Name:&str, Doc:&str, Rows:&[String]) -> String {

	if Rows.is_empty() {
		return ::Generator::Render::Template::Fill(
			include_str!("Render/Block_Empty.template"),

			&[("NAME", Name), ("DOC", Doc)],
		);
	}

	let mut Body = String::new();

	for Row in Rows {
		let _ = write!(Body, "\t\t\"{}\",\n", EscapeRust(Row));
	}

	::Generator::Render::Template::Fill(
		include_str!("Render/Block.template"),

		&[("NAME", Name), ("DOC", Doc), ("ROWS", Body.as_str())],
	)
}

/// Escape a string literal for the generated Rust source.
fn EscapeRust(Text:&str) -> String {

	Text.replace('\\', "\\\\").replace('"', "\\\"")
}

use std::fmt::Write as _;
