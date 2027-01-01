//! # Validate::Check::Store_Domain_Names: the Store substrate names no editor domain vocabulary
//!
//! ## Contract
//!
//! - Scans `Substrate/Store/Source` recursively for the editor/wire domain
//!   names `createDecorator` and `registerChannel`; the Store substrate is
//!   domain-neutral and delegates editor vocabulary to the Elements.
//! - The token scan reads identifiers and decoded string literals; comments and
//!   `#[doc = ...]` attributes are dropped by the shared
//!   `crate::Validate::Rust_Source` tokenizer, so documentation prose that
//!   names the upstream API never counts as Store code.
//! - Every identifier or string occurrence is an `Error` naming the relative
//!   path, line, token and domain name; a source that fails to lex is an
//!   `Error` naming the file.
//! - `MUST` be read-only; it never writes or regenerates.
//!
//! ## Limits
//!
//! - Fixed domain-name list; a renamed or additional editor vocabulary is not
//!   detected until the `Domain_Names` table is extended.
//! - Occurrences constructed at runtime by concatenation are not detected.

/// Report editor domain names found in Store source tokens.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("store-domain-names");

	let Settings = Walk_Options {
		Extensions: Some(&[".rs"]),

		Ignore_Directories: &[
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
		],

		Ignore_File: None,

		Max_Bytes: None,
	};

	let mut Scanned = 0usize;

	let mut Hits: Vec<String> = Vec::new();

	let mut Failures: Vec<String> = Vec::new();

	for File in Walk(&Root.join("Substrate/Store/Source"), &Settings) {
		let Relative = Relative_To(&Root, &File);

		let Text = match Read_Text(&File) {
			Ok(Text) => Text,

			Err(Why) => {
				Failures.push(Why);

				continue;
			},
		};

		Scanned += 1;

		let Tokens = match crate::Validate::Rust_Source::Tokenize(&Text) {
			Ok(Tokens) => Tokens,

			Err(Why) => {
				Failures.push(format!("{Relative}: {Why}"));

				continue;
			},
		};

		for Token in &Tokens {
			if !matches!(
				Token.Kind,
				crate::Validate::Rust_Source::Token_Kind::Ident
					| crate::Validate::Rust_Source::Token_Kind::String
			) {
				continue;
			}

			for Domain in Domain_Names {
				if Token.Text.contains(Domain.Name) {
					Hits.push(format!(
						"{Relative}:{}: domain name `{}` in Store source; {}",
						Token.Line, Domain.Name, Domain.Why
					));
				}
			}
		}
	}

	for Why in &Failures {
		Out.Error("readable", Why);
	}

	for Hit in &Hits {
		Out.Error("domain-name", Hit);
	}

	if Hits.is_empty() {
		Out.Pass(
			"domain-name",
			&format!(
				"{Scanned} Store source file(s) scanned; no editor domain names"
			),
		);
	}

	Out
}

/// One forbidden editor domain name.
struct Domain_Name {
	/// Literal token substring to reject.
	Name: &'static str,

	/// Why the Store substrate must not name it.
	Why: &'static str,
}

const Domain_Names: &[Domain_Name] = &[
	Domain_Name {
		Name: "createDecorator",

		Why: "the decorator binding is editor service vocabulary owned by the Elements and derivations, not the Store substrate",
	},
	Domain_Name {
		Name: "registerChannel",

		Why: "the channel registration is editor service vocabulary owned by the Elements and derivations, not the Store substrate",
	},
];

use ::ValidateModel::{
	Options,
	Report,
	Repository::{Read_Text, Relative_To, Walk, Walk_Options},
};
