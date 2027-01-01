//! # Validate::Check::Store_Seal_Scratch: Store source seal and test scratch ratchets
//!
//! ## Contract
//!
//! - Scans `Substrate/Store/Source` recursively for hand-rolled seal checks
//!   that duplicate the canonical sealing owners (`Operational::Seal` and
//!   `Store::Foundation::Seal`): the fixed token sequences `for (Field, Value)
//!   in`, `!= Computed`, `Model::Digest_Of(&format!` and
//!   `S!(crate::Foundation::Family::Has_Row`.
//! - Every finding is an `Error` naming the relative path, line, pattern id and
//!   the canonical replacement; the Store seal row-lookup owner
//!   `Substrate/Store/Source/Foundation/Seal.rs` and the typed `Allowed`
//!   verification/audit comparisons are exempt with a stated reason.
//! - Scans `Substrate/Store/Test` recursively, excluding `Support.rs` and any
//!   `Support` path component, for hand-rolled temp directories
//!   (`std::env::temp_dir`); tests create scratch directories through
//!   `Support::Shared::Scratch` instead.
//! - Tokens come from `crate::Validate::Rust_Source`, so comments and `#[doc =
//!   ...]` attributes never count as code; a source that fails to lex is an
//!   `Error` naming the file rather than a silent skip.
//! - `MUST` be read-only; it never writes or regenerates.
//!
//! ## Limits
//!
//! - Fixed token-sequence scan, not a type-resolved analysis: a macro-generated
//!   or aliased equivalent is not detected.
//! - Test scratch detection names the canonical temp-directory call only, not
//!   other hand-built filesystem paths.

/// Report hand-rolled seal checks in Store source and hand-rolled temp
/// directories in Store tests.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("store-seal-scratch");

	let Settings = Walk_Options {
		Extensions: Some(&[".rs"]),

		Ignore_Directories,

		Ignore_File: None,

		Max_Bytes: None,
	};

	let mut Read_Failures: Vec<String> = Vec::new();

	// --- Hand-rolled seal checks in Store source ---
	let mut Source_Files = 0usize;

	let mut Seal_Hits: Vec<String> = Vec::new();

	for File in Walk(&Root.join("Substrate/Store/Source"), &Settings) {
		let Relative = Relative_To(&Root, &File);

		let Text = match Read_Text(&File) {
			Ok(Text) => Text,

			Err(Why) => {
				Read_Failures.push(Why);

				continue;
			},
		};

		Source_Files += 1;

		let Tokens = match crate::Validate::Rust_Source::Tokenize(&Text) {
			Ok(Tokens) => Tokens,

			Err(Why) => {
				Read_Failures.push(format!("{Relative}: {Why}"));

				continue;
			},
		};

		for Pattern in Patterns {
			if Allowed(&Relative, Pattern.ID) {
				continue;
			}

			for Line in crate::Validate::Rust_Source::Find_Sequence(
				&Tokens,
				Pattern.Sequence,
			) {
				Seal_Hits.push(format!(
					"{Relative}:{Line}: hand-rolled seal check `{}`; {}",
					Pattern.ID, Pattern.Why
				));
			}
		}
	}

	// --- Hand-rolled temp directories in Store tests ---
	let mut Test_Files = 0usize;

	let mut Scratch_Hits: Vec<String> = Vec::new();

	for File in Walk(&Root.join("Substrate/Store/Test"), &Settings) {
		if Support_Path(&File) {
			continue;
		}

		let Relative = Relative_To(&Root, &File);

		let Text = match Read_Text(&File) {
			Ok(Text) => Text,

			Err(Why) => {
				Read_Failures.push(Why);

				continue;
			},
		};

		Test_Files += 1;

		let Tokens = match crate::Validate::Rust_Source::Tokenize(&Text) {
			Ok(Tokens) => Tokens,

			Err(Why) => {
				Read_Failures.push(format!("{Relative}: {Why}"));

				continue;
			},
		};

		for Line in crate::Validate::Rust_Source::Find_Sequence(
			&Tokens,
			Temporary_Directory,
		) {
			Scratch_Hits.push(format!(
				"{Relative}:{Line}: hand-rolled temp directory `std::env::temp_dir`; use Support::Shared::Scratch/Fixture"
			));
		}
	}

	for Why in &Read_Failures {
		Out.Error("readable", Why);
	}

	for Hit in &Seal_Hits {
		Out.Error("seal-check", Hit);
	}

	if Seal_Hits.is_empty() {
		Out.Pass(
			"seal-check",
			&format!(
				"{Source_Files} Store source file(s) scanned; no hand-rolled seal checks"
			),
		);
	}

	for Hit in &Scratch_Hits {
		Out.Error("test-scratch", Hit);
	}

	if Scratch_Hits.is_empty() {
		Out.Pass(
			"test-scratch",
			&format!(
				"{Test_Files} Store test file(s) scanned; no hand-rolled temp directories"
			),
		);
	}

	Out
}

/// One hand-rolled seal-check token sequence.
struct Seal_Pattern {
	/// Stable pattern id used in the finding and the `Allowed` rows.
	ID: &'static str,

	/// Consecutive ident/punct token texts.
	Sequence: &'static [&'static str],

	/// Canonical replacement named in the finding.
	Why: &'static str,
}

/// One allowed seal-check exception with its reason.
struct Allowed_Seal {
	/// Repository-relative file path.
	Path: &'static str,

	/// Pattern id, or `*` for the whole owner file.
	Pattern: &'static str,

	/// Why the comparison is not a hand-rolled seal refusal.
	Reason: &'static str,
}

const Patterns: &[Seal_Pattern] = &[
	Seal_Pattern {
		ID: "field-value-loop",

		Sequence: &["for", "(", "Field", ",", "Value", ")", "in"],

		Why: "validate terminal fields through Operational::Seal::Require or Terminal_Consistent",
	},
	Seal_Pattern {
		ID: "not-equal-computed",

		Sequence: &["!", "=", "Computed"],

		Why: "compare stored and computed digests through Operational::Seal::Sealed",
	},
	Seal_Pattern {
		ID: "digest-of-format",

		Sequence: &["Model", ":", ":", "Digest_Of", "(", "&", "format", "!"],

		Why: "compute digests through Operational::Seal::Digest instead of a formatted string",
	},
	Seal_Pattern {
		ID: "family-has-row-macro",

		Sequence: &[
			"S",
			"!",
			"(",
			"crate",
			":",
			":",
			"Foundation",
			":",
			":",
			"Family",
			":",
			":",
			"Has_Row",
		],

		Why: "look up rows through Store::Foundation::Seal::Known instead of the S! Has_Row shorthand",
	},
];

const Allowed_Rows: &[Allowed_Seal] = &[
	Allowed_Seal {
		Path: "Substrate/Store/Source/Foundation/Seal.rs",

		Pattern: "*",

		Reason: "the canonical Store row-lookup owner delegates to Foundation::Family::Has_Row",
	},
	Allowed_Seal {
		Path: "Substrate/Store/Source/Shard/Verify.rs",

		Pattern: "not-equal-computed",

		Reason: "Shard::Verify reports stored-versus-computed digest drift as a Mismatch row; Operational::Seal::Sealed owns validation refusals",
	},
	Allowed_Seal {
		Path: "Substrate/Store/Source/Derived/Audit.rs",

		Pattern: "not-equal-computed",

		Reason: "Derived::Audit reports stored-versus-computed digest drift as an audit string; it never refuses a write",
	},
];

const Temporary_Directory: &[&str] =
	&["std", ":", ":", "env", ":", ":", "temp_dir"];

const Ignore_Directories: &[&str] = &[
	"Target",
	"Dependency",
	"node_modules",
	"Documentation",
	"dist",
	"build",
	".git",
	".turbo",
	".astro",
	"coverage",
];

fn Allowed(Path: &str, Pattern: &str) -> bool {
	Allowed_Rows.iter().any(|Each| {
		Each.Path == Path && (Each.Pattern == "*" || Each.Pattern == Pattern)
	})
}

fn Support_Path(Path: &std::path::Path) -> bool {
	if Path.file_name().and_then(|Each| Each.to_str()) == Some("Support.rs") {
		return true;
	}

	Path.components().any(|Each| Each.as_os_str().to_str() == Some("Support"))
}

use ::ValidateModel::{
	Options,
	Report,
	Repository::{Read_Text, Relative_To, Walk, Walk_Options},
};
