//! # Test::Validate::Validator::Store::store_terminal_defaults_checks_live_exit_lines: Store terminal defaults checks live exit lines.

/// Store terminal defaults checks live exit lines.
#[test]
fn store_terminal_defaults_checks_live_exit_lines() {
	use Check::Store_Terminal_Defaults::{Check_Rows, Run};

	let Fixture = Scratch("store-terminal-defaults");

	let Relative = "Element/Probe/Source/Exit.rs";

	Write_Fixture(
		&Fixture,
		Relative,
		"pub fn First() {\n\tstd::process::exit(1);\n}\n\npub fn Clean() -> usize {\n\t1\n}\n",
	);

	let Row = |ID: &str, Trigger: &str| {
		Store::Lifecycle::Terminal::Type {
			ID: String::from(ID),

			Owner: String::from("Probe"),

			Kind: String::from("ExitCode"),

			Trigger: String::from(Trigger),

			Code: String::from("1"),

			Cleanup: vec![],

			Gate: String::from("cargo test -p Build"),
		}
	};

	let Live = format!("{Relative}:2");

	let Valid = Check_Rows(&Fixture, &[Row("ProbeExit", &Live)]);

	assert!(Valid.is_empty(), "{Valid:?}");

	let Not_Exit =
		Check_Rows(&Fixture, &[Row("ProbeExit", &format!("{Relative}:6"))]);

	assert!(
		Not_Exit.iter().any(|Each| Each.contains("not exit-shaped")),
		"{Not_Exit:?}"
	);

	let Blank =
		Check_Rows(&Fixture, &[Row("ProbeExit", &format!("{Relative}:4"))]);

	assert!(Blank.iter().any(|Each| Each.contains("blank line")), "{Blank:?}");

	let Missing = Check_Rows(
		&Fixture,
		&[Row("ProbeExit", "Element/Probe/Source/Absent.rs:1")],
	);

	assert!(
		Missing.iter().any(|Each| Each.contains("does not resolve")),
		"{Missing:?}"
	);

	let Duplicate = Check_Rows(
		&Fixture,
		&[Row("ProbeExit", &Live), Row("ProbeExit", &Live)],
	);

	assert!(
		Duplicate
			.iter()
			.any(|Each| Each.contains("duplicate terminal default id")),
		"{Duplicate:?}"
	);

	let Boundary = Check_Rows(
		&Fixture,
		&[Row("HardKillCocoon", &format!("{Relative}:6"))],
	);

	assert!(Boundary.is_empty(), "{Boundary:?}");

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root: Some(Fixture.clone()),

		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "terminal-defaults"
		}),
		"{:?}",
		Outcome.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::{Options, Report};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::{
	Scratch::Fn as Scratch,
	Write_Fixture::Fn as Write_Fixture,
};
