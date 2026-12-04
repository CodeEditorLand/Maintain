//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Format/Kind.rs
//=============================================================================//
// Module: Kind
//
// Brief Description: The closed set of formatting passes.
//
// WHY THIS EXISTS:
// ================
//
// The tree is formatted by four programs and by two rules that are not
// programs at all: the line ending and the final newline belong to the
// repository, and a table inside a Markdown file is text a pass can read,
// so both are normalised in Rust while each language is handed to the
// program that already owns it. Naming all six as one closed set is what
// lets `--only` select from the same vocabulary the report counts, and it
// is why a file is the target of exactly one formatter plus the line-ending
// rule rather than of a list of strings.
//
// WHAT IT REFUSES:
// ================
//
// - A catch-all: there is no `Other`, so a file this pass does not
//   understand is never a target.
// - A second vocabulary: the two variants whose `--only` spelling is the
//   tool's name declare that spelling here, so a report line and a command
//   line cannot disagree about what a pass is called.
// - Behaviour: a variant names a pass, never how it runs.
//=============================================================================//

use clap::ValueEnum;

/// The closed set of formatting passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Kind {
	/// Format shell scripts with `shfmt`.
	Shell,

	/// Format Rust with `rustfmt`.
	Rust,

	/// Format every file Prettier owns: TypeScript, JavaScript, JSON,
	/// styles, markup, templates, TOML and YAML.
	#[value(name = "prettier")]
	TypeScript,

	/// Format Python with `ruff format`.
	Python,

	/// Normalise the tables inside a Markdown file.
	Markdown,

	/// Normalise the line endings and the final newline of a text file.
	#[value(name = "dos2unix")]
	LineEnding,
}
