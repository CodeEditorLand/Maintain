//! # Validate::Check::Factory_Shape_Definition: Definition.rs shape declarations equal the compiled shared lexicon
//!
//! ## Contract
//!
//! - Reads the authored `Substrate/Factory/Source/Definition.rs` and compiles
//!   its `L!` block through `Factory::Global::Compile::Source::Fn`, then reads
//!   the compiled-in shared lexicon through `Factory::Global::Compile::Fn`.
//! - Every shape name declared on disk MUST equal the compiled shared lexicon's
//!   shape names exactly: a declared shape missing from the compiled table or a
//!   compiled shape the authored definition does not declare is an `Error`. The
//!   authored block MUST be the shared block (not `local`), declare a non-empty
//!   unique shape set, and compile without error.
//! - The comparison uses typed `Factory`/`Lexical` compiled table rows, not a
//!   line scan; an unreadable file or a lexeme compile failure is reported with
//!   the relative path.
//! - `MUST` be read-only; it never writes or regenerates.
//!
//! ## Limits
//!
//! - Shape-name parity only; the shape templates and atom rows are compiled by
//!   the same `Lexical` grammar and are exercised by the Factory lexicon tests.
//! - The compiled table comes from `include_str!`, so parity detects an on-disk
//!   definition that drifted from the compiled binary source.

/// Report authored Definition.rs shapes that differ from the compiled shared
/// lexicon.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("factory-shape-definition");

	let Relative = "Substrate/Factory/Source/Definition.rs";

	let Source = match Read_Text(&Root.join(Relative)) {
		Ok(Source) => Source,

		Err(Why) => {
			Out.Error("readable", &format!("{Relative}: {Why}"));

			return Out;
		},
	};

	let Authored = match Factory::Global::Compile::Source::Fn(&Source) {
		Ok(Table) => Table,

		Err(Why) => {
			Out.Error("definition", &format!("{Relative}: {Why}"));

			return Out;
		},
	};

	if Authored.Body.Local {
		Out.Error(
			"definition",
			&format!(
				"{Relative} declares a local `L!` block; it must hold the shared lexicon"
			),
		);
	}

	let Compiled = match Factory::Global::Compile::Fn() {
		Ok(Table) => Table,

		Err(Why) => {
			Out.Error("compiled", &Why);

			return Out;
		},
	};

	let Declared: Vec<String> =
		Authored.Body.Shape.iter().map(|Each| Each.Name.clone()).collect();

	let Compiled_Names: Vec<String> =
		Compiled.Body.Shape.iter().map(|Each| Each.Name.clone()).collect();

	if Declared.is_empty() {
		Out.Error(
			"shape-definition",
			&format!("{Relative} declares no shapes"),
		);
	}

	let mut Unique = Declared.clone();

	Unique.sort();

	Unique.dedup();

	if Unique.len() != Declared.len() {
		Out.Error(
			"shape-definition",
			&format!("{Relative} declares duplicate shapes"),
		);
	}

	let Difference = Diff_Sets(&Declared, &Compiled_Names);

	for Name in &Difference.Missing {
		Out.Error(
			"shape-definition",

			&format!(
				"authored shape `{Name}` in {Relative} is missing from the compiled shared lexicon; compile through Lexical::Pipeline::Compile"
			),
		);
	}

	for Name in &Difference.Extra {
		Out.Error(
			"shape-definition",

			&format!(
				"compiled shared lexicon carries shape `{Name}` that {Relative} does not declare; regenerate from the single authored definition"
			),
		);
	}

	if Out.Results.iter().all(|Each| Each.Level != Report::Level::Error) {
		Out.Pass(
			"shape-definition",
			&format!(
				"{} authored shape(s) in {Relative} equal the compiled shared lexicon",
				Declared.len()
			),
		);
	}

	Out
}

use ::ValidateModel::{
	Options,
	Report,
	Repository::{Diff_Sets, Read_Text},
};
