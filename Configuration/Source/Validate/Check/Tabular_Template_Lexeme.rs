//! # Validate::Check::Tabular_Template_Lexeme: Tabular's local lexeme names only `S`
//!
//! ## Contract
//!
//! - `Substrate/Tabular/Source/Template.rs` MUST declare exactly one `L!`
//!   lexeme block and it MUST be the local `S` block: `Local` true, `Name` `S`,
//!   no compiled atoms and no compiled shapes.
//! - The block content is compiled through the canonical
//!   `Factory::Local::Compile::Fn` row parser; the `L!` block count comes from
//!   the shared `crate::Validate::Rust_Source` token stream so a second (shared
//!   or local) block cannot hide behind the local filter.
//! - A crate-specific atom or shape, a misnamed or non-local block, a second
//!   block, an unreadable file or a lexeme compile failure is an `Error`.
//! - `MUST` be read-only; it never writes or regenerates.
//!
//! ## Limits
//!
//! - Source gate over one authored template file; the shared shape expansion
//!   itself stays with the crate unit test and `Factory::Expand`.
//! - Comments and `#[doc = ...]` attributes are ignored by the token count, so
//!   documentation examples never declare a block.

/// Report a Tabular template that declares anything but the local `S` lexeme.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("tabular-template-lexeme");

	let Relative = "Substrate/Tabular/Source/Template.rs";

	let Source = match Read_Text(&Root.join(Relative)) {
		Ok(Source) => Source,

		Err(Why) => {
			Out.Error("readable", &format!("{Relative}: {Why}"));

			return Out;
		},
	};

	match crate::Validate::Rust_Source::Tokenize(&Source) {
		Ok(Tokens) => {
			let Blocks = Count_Lexeme_Blocks(&Tokens);

			if Blocks != 1 {
				Out.Error(
					"lexeme-blocks",

					&format!(
						"{Relative} declares {Blocks} `L!` lexeme block(s); it must declare only the local `S` block"
					),
				);
			}
		},

		Err(Why) => Out.Error("lexeme-blocks", &format!("{Relative}: {Why}")),
	}

	let Tables = match Factory::Local::Compile::Fn(&Source) {
		Ok(Tables) => Tables,

		Err(Why) => {
			Out.Error("lexeme", &format!("{Relative}: {Why}"));

			return Out;
		},
	};

	if Tables.is_empty() {
		Out.Error(
			"lexeme",
			&format!(
				"{Relative} declares no local `L! {{ local S }}` lexeme block"
			),
		);
	}

	if Tables.len() > 1 {
		Out.Error(
			"lexeme",
			&format!(
				"{Relative} declares {} local lexeme blocks; only `S` is allowed",
				Tables.len()
			),
		);
	}

	for Table in &Tables {
		if Table.Body.Name.as_deref() != Some("S") {
			Out.Error(
				"lexeme-name",

				&format!(
					"{Relative} declares local lexeme `{}`; the Tabular lexeme must be named `S`",

					Table.Body.Name.as_deref().unwrap_or("")
				),
			);
		}

		if !Table.Body.Atom.is_empty() {
			let Names: Vec<String> =
				Table.Body.Atom.iter().map(|Each| Each.Name.clone()).collect();

			Out.Error(
				"lexeme-atom",

				&format!(
					"{Relative} declares crate-specific lexeme atom(s): {}; atoms belong in the shared Factory lexicon",

					Names.join(", ")
				),
			);
		}

		if !Table.Body.Shape.is_empty() {
			let Names: Vec<String> =
				Table.Body.Shape.iter().map(|Each| Each.Name.clone()).collect();

			Out.Error(
				"lexeme-shape",

				&format!(
					"{Relative} declares crate-specific lexeme shape(s): {}; shapes belong in the shared Factory lexicon",

					Names.join(", ")
				),
			);
		}
	}

	if Out.Results.iter().all(|Each| Each.Level != Report::Level::Error) {
		Out.Pass(
			"lexeme",
			&format!(
				"{Relative} declares only the local `S` lexeme over Lexeme::L"
			),
		);
	}

	Out
}

fn Count_Lexeme_Blocks(
	Tokens: &[crate::Validate::Rust_Source::Token_Row],
) -> usize {
	let mut Count = 0usize;

	for Index in 0..Tokens.len() {
		let Matched = Tokens[Index].Kind
			== crate::Validate::Rust_Source::Token_Kind::Ident
			&& Tokens[Index].Text == "L"
			&& Tokens.get(Index + 1).is_some_and(|Each| {
				Each.Kind == crate::Validate::Rust_Source::Token_Kind::Punct
					&& Each.Text == "!"
			})
			&& Tokens.get(Index + 2).is_some_and(|Each| {
				Each.Kind == crate::Validate::Rust_Source::Token_Kind::Punct
					&& Each.Text == "{"
			});

		if Matched {
			Count += 1;
		}
	}

	Count
}

use ::ValidateModel::{Options, Report, Repository::Read_Text};
