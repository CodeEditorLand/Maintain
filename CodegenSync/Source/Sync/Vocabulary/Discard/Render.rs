//! # CodegenSync::Sync::Vocabulary::Discard::Render: render the discard vocabulary as a typed Rust table
//!
//! ## Contract
//!
//! - `Fn(Found:&[Record::Struct]) -> Type<String>`: render the discard
//!   vocabulary as a typed Rust table with `SOURCE`, `COUNT`, `Row` and
//!   `REASONS`, sorted by (Reason, File), with every string literal body
//!   escaped through `Hosted::Escape::Rust::Fn`.
//! - `MUST NOT` write; the caller owns the dry-run and write decision.

/// Render the discard vocabulary as a typed Rust table.
pub fn Fn(Found:&[Record::Struct]) -> Type<String> {
	let mut Text = String::new();

	Text.push_str(
		"// One typed discard reason row per intentional null acknowledgement in the Mountain IPC handler tree.\n",
	);

	Text.push_str("// Do not edit by hand; run `Maintain Codegen Sync`.\n\n");

	let _ = write!(
		Text,
		"/// The generator that wrote this table.\npub const SOURCE: &str = {};\n\n",
		RustString(super::Constants::Producer::Const),
	);

	let _ = write!(
		Text,
		"/// Number of acknowledgement rows.\npub const COUNT: usize = {}usize;\n\n",
		Found.len(),
	);

	Text.push_str(
		"/// One intentional null acknowledgement row.\n#[allow(non_snake_case)]\n#[derive(Clone, Copy, Debug)]\npub struct Row {\n",
	);

	Text.push_str("\t/// The reason literal text passed to `Reason::New`.\n\tpub Reason: &'static str,\n\n");

	Text.push_str("\t/// The source file path relative to the Land root.\n\tpub File: &'static str,\n}\n\n");

	Text.push_str(
		"/// Every acknowledgement row, sorted by (Reason, File).\npub const REASONS: &[Row] = &[\n",
	);

	for Each in Found {
		let _ = write!(
			Text,
			"\tRow {{ Reason: {}, File: {} }},\n",
			RustString(&Each.Reason),
			RustString(&Each.File),
		);
	}

	Text.push_str("];\n");

	Ok(Text)
}

/// Quote and escape one Rust string literal.
fn RustString(Text:&str) -> String {
	format!("\"{}\"", Hosted::Escape::Rust::Fn(Text))
}

use std::fmt::Write as _;

use ::DeriveDiscard::Discard::Project::Record;
use ::Generator::Runtime::Error::Result::Type;
