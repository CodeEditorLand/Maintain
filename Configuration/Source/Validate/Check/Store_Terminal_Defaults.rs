//! # Validate::Check::Store_Terminal_Defaults: default Terminal triggers resolve to live exit-shaped source lines
//!
//! ## Contract
//!
//! - Consumes the typed `Store::Lifecycle::Terminal::Defaults()` rows and checks
//!   that they are non-empty, their ids and triggers are unique and non-empty,
//!   every trigger has the `file:line` form with a positive 1-based line, the
//!   file resolves under the Land root, the line exists and is non-blank, and
//!   the line is exit-shaped through the canonical
//!   `Store::Build::Check::Run::Boundary::Every_Exit_Is_Modelled::Is_Exit_Shaped`
//!   owner.
//! - The hard-kill row `HardKillCocoon` is a boundary-only call site (the
//!   wrapper boundary, not an exit-shaped call line) and is exempt from the
//!   exit-shape check only.
//! - Every violation is an `Error` naming the terminal id and its trigger;
//!   `MUST` be read-only and never writes or regenerates.
//!
//! ## Limits
//!
//! - Checks the declared defaults against live source lines; it does not run
//!   `Every_Exit_Is_Modelled` over the full exit-site scan (that remains the
//!   Store Build check) and does not open the persisted store.
//! - The trigger path is resolved against the Land root only; a path that
//!   escapes the root is reported as unresolvable.

/// Report default Terminal triggers that do not resolve to live exit-shaped
/// source lines.
pub fn Run(Options:&Options::ValidateModelOptionsRow) -> Report::Report {

	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("store-terminal-defaults");

	let Rows = Store::Lifecycle::Terminal::Defaults();

	let Problems = Check_Rows(&Root, &Rows);

	if Problems.is_empty() {
		Out.Pass(
			"terminal-defaults",

			&format!(
				"{} default terminal trigger(s) resolve to live exit-shaped source lines",

				Rows.len()
			),
		);
	} else {
		for Problem in &Problems {
			Out.Error("terminal-defaults", Problem);
		}
	}

	Out
}

/// Check every default terminal row against its live trigger line.
pub fn Check_Rows(
	Root:&std::path::Path,

	Rows:&[Store::Lifecycle::Terminal::Type],
) -> Vec<String> {

	let mut Problems:Vec<String> = Vec::new();

	if Rows.is_empty() {
		Problems.push(String::from("no default Terminal row is declared"));
	}

	let mut IDs:BBTreeSet<String> = BBTreeSet::new();

	let mut Triggers:BBTreeSet<String> = BBTreeSet::new();

	for Row in Rows {
		if Row.ID.trim().is_empty() {
			Problems.push(String::from("terminal default has an empty id"));
		} else if !IDs.insert(Row.ID.clone()) {
			Problems.push(format!("duplicate terminal default id `{}`", Row.ID));
		}

		if Row.Trigger.trim().is_empty() {
			Problems.push(format!("terminal `{}` has an empty trigger", Row.ID));

			continue;
		}

		if !Triggers.insert(Row.Trigger.clone()) {
			Problems.push(format!(
				"duplicate terminal default trigger `{}` (terminal `{}`)",

				Row.Trigger,

				Row.ID
			));
		}

		let Some((File, Line)) = Row.Trigger.rsplit_once(':') else {
			Problems.push(format!(
				"terminal `{}` trigger `{}` has no `path:line` form",

				Row.ID,

				Row.Trigger
			));

			continue;
		};

		if File.is_empty() {
			Problems.push(format!(
				"terminal `{}` trigger `{}` names no file",

				Row.ID,

				Row.Trigger
			));

			continue;
		}

		let Ok(Number) = Line.parse::<usize>() else {
			Problems.push(format!(
				"terminal `{}` trigger `{}` line is not a 1-based number",

				Row.ID,

				Row.Trigger
			));

			continue;
		};

		if Number == 0 {
			Problems.push(format!(
				"terminal `{}` trigger `{}` line is not 1-based",

				Row.ID,

				Row.Trigger
			));

			continue;
		}

		let Text = match Read_Text(&Root.join(File)) {
			Ok(Text) => Text,

			Err(Why) => {
				Problems.push(format!(
					"terminal `{}` trigger `{}` does not resolve: {Why}",

					Row.ID,

					Row.Trigger
				));

				continue;
			},
		};

		let Lines:Vec<&str> = Text.lines().collect();

		if Number > Lines.len() {
			Problems.push(format!(
				"terminal `{}` trigger `{}` is past the end of {File} ({} lines)",

				Row.ID,

				Row.Trigger,

				Lines.len()
			));

			continue;
		}

		let Source_Line = Lines[Number - 1];

		if Source_Line.trim().is_empty() {
			Problems.push(format!(
				"terminal `{}` trigger `{}` points at a blank line",

				Row.ID,

				Row.Trigger
			));

			continue;
		}

		if !Boundary_Only.contains(&Row.ID.as_str())

			&& !Store::Build::Check::Run::Boundary::Every_Exit_Is_Modelled::Is_Exit_Shaped(
				Source_Line,
			)

		{
			Problems.push(format!(
				"terminal `{}` trigger `{}` is not exit-shaped: {}",

				Row.ID,

				Row.Trigger,

				Source_Line.trim()
			));
		}
	}

	Problems
}

/// Rows whose trigger is the wrapper boundary rather than an exit-shaped call
/// line.
const Boundary_Only:&[&str] = &["HardKillCocoon"];

use bbtree::unsync::BBTreeSet;

use ::ValidateModel::{
	Options,
	Report,
	Repository::Read_Text,
};
