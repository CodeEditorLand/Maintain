//! # Test::Run: run the crate's tests, or check it, through Carnage or cargo
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <Check>, <DryRun>) -> Type<()>`: runs `carnage check` when
//!   `Check` is true and `carnage test` otherwise from `LandRoot` when
//!   `carnage` resolves on `PATH`, otherwise runs `cargo check` / `cargo test`;
//!   reprints both streams, and fails on a non-zero exit.
//! - `Run_Rust(<LandRoot>, <Package_Dir>, <Package_Name>, <Target>, <Filters>,
//!   <Check>, <DryRun>)`: runs only the selected Rust test target of one Cargo
//!   package (`--test <Target>` for an integration target, `--lib` for the
//!   library target, `-- <Filters>` test-name filters) through the same
//!   `carnage`/`cargo` seam; `Check` runs `cargo check`/`carnage check` for the
//!   package instead of running tests. Target-selected test runs prefer
//!   `carnage test -w . -p <Package_Name> --test <Target> -- <Filters>`;
//!   library-target, check and no-carnage runs use `cargo` with
//!   `--manifest-path <Package_Dir>/Cargo.toml`.
//! - `Run_Vitest(<LandRoot>, <Package_Dir>, <Path>, <Filters>, <DryRun>)`: runs
//!   the selected vitest suite (`pnpm exec vitest run <relative path>`, or the
//!   whole package suite when `Path` is empty) with the package directory as
//!   the working directory through `Runtime::Command::Run::Fn`; a non-empty
//!   `Filters` list is passed as `--testNamePattern <pattern>` built by
//!   `Title_Pattern`, selecting the exact test titles (escaped literal
//!   alternation) inside the file.
//! - `Title_Pattern(<Filters>) -> String` and `Vitest_Arguments(<Package_Dir>,
//!   <Path>, <Filters>) -> Vec<String>`: the deterministic vitest title pattern
//!   and argument list shared by `Run_Vitest` and tests.
//! - `Run_TypeCheck(<LandRoot>, <Path>, <Fast>, <SkipLibCheck>, <DryRun>)`:
//!   type-checks one script file or project directory through the shared
//!   in-process `Generator::TypeCheck::Fn` owner and fails on any error.
//! - `MUST` fall back to `cargo` when `carnage` is absent from `PATH`
//!   (mechanism: `Runtime::Command::Has::Fn` selects the program).
//! - `MUST` spawn only through `Runtime::Command::Run::Fn` (mechanism: single
//!   call site for every selected runner in `Execute`).
//! - `MUST NOT` run when `DryRun` is true: prints the command and returns
//!   `Ok(())` (mechanism: `if DryRun` early return).
//! - Refuses a non-zero exit: returns `Enum::Refused` naming the selected
//!   program, subcommand and code (mechanism: `match` on `Done.Code`).
//!
//! ## Limits
//!
//! - Mechanism-only exception: `Test::Run` owns external process invocation
//!   only; it declares no row or measurement type and every suite/plan/summary
//!   it serves is a canonical `Test::Impact` Container row.
//! - Does not select tests; `Test::Impact` owns incremental selection and
//!   cached pass outcomes, while this module only runs the full crate suite
//!   (`Fn`) or one selected suite (`Run_Rust`, `Run_Vitest`, `Run_TypeCheck`).
//! - Uses the external `cargo` or optional `carnage` toolchain; there is no
//!   in-process Rust test runner.
//! - Does not capture or filter the child output; both streams are reprinted
//!   verbatim.
//! - Does not configure Carnage: a missing daemon or driver is Carnage's own
//!   fallback path.

/// The program that runs the requested Cargo operation: Carnage when it is on
/// `PATH`, Cargo otherwise.
fn Select_Program(Carnage: bool) -> &'static str {
	match Carnage {
		true => "carnage",

		false => "cargo",
	}
}

/// Run the crate's tests, or check it, from the Land root.
///
/// # Errors
///
/// Returns `Err` when the selected cargo or Carnage process cannot be started
/// or exits non-zero.
pub fn Fn(LandRoot: &Path, Check: bool, DryRun: bool) -> ErrorResultType<()> {
	let Args: [&str; 1] = match Check {
		true => ["check"],

		false => ["test"],
	};

	let Program = Select_Program(Command::Has::Fn("carnage"));

	println!("  run\t{} {}\t{}", Program, Args[0], LandRoot.display());

	if DryRun {
		return Ok(());
	}

	let Done = ::Runtime::Command::Run::Fn(Program, &Args, LandRoot)?;

	print!("{}{}", Done.Stdout, Done.Stderr);

	match Done.Code {
		0 => Ok(()),

		Code => {
			Err(RuntimeErrorEnum::Refused(format!(
				"{} {} exited {}",
				Program, Args[0], Code
			)))
		},
	}
}

/// Run one command through the shared process seam and refuse a non-zero exit.
fn Execute(
	Program: &str,

	Args: &[String],

	Directory: &Path,

	DryRun: bool,
) -> ErrorResultType<()> {
	let Shown: Vec<&str> = Args.iter().map(String::as_str).collect();

	println!("  run\t{} {}\t{}", Program, Shown.join(" "), Directory.display());

	if DryRun {
		return Ok(());
	}

	let Done = ::Runtime::Command::Run::Fn(Program, &Shown, Directory)?;

	print!("{}{}", Done.Stdout, Done.Stderr);

	match Done.Code {
		0 => Ok(()),

		Code => {
			Err(RuntimeErrorEnum::Refused(format!(
				"{} {} exited {}",
				Program,
				Shown.join(" "),
				Code
			)))
		},
	}
}

/// Run only the selected test target and filters of one Cargo package.
///
/// # Errors
///
/// Returns `Err` when the selected cargo or Carnage process cannot be started
/// or exits non-zero.
pub fn Run_Rust(
	LandRoot: &Path,

	Package_Dir: &str,

	Package_Name: &str,

	Target: &str,

	Filters: &[String],

	Check: bool,

	DryRun: bool,
) -> ErrorResultType<()> {
	let Manifest = format!("{Package_Dir}/Cargo.toml");

	let Carnage = Command::Has::Fn("carnage");

	if Carnage && !Target.is_empty() && !Check {
		let mut Args: Vec<String> = vec![
			String::from("test"),
			String::from("-w"),
			String::from("."),
			String::from("-p"),
			Package_Name.to_string(),
			String::from("--test"),
			Target.to_string(),
		];

		if !Filters.is_empty() {
			Args.push(String::from("--"));

			Args.extend(Filters.iter().cloned());
		}

		return Execute("carnage", &Args, LandRoot, DryRun);
	}

	let Program = match Carnage && Check {
		true => "carnage",

		false => "cargo",
	};

	let mut Args: Vec<String> = vec![match Check {
		true => String::from("check"),

		false => String::from("test"),
	}];

	match Program {
		"carnage" => {
			Args.extend([
				String::from("-w"),
				String::from("."),
				String::from("-p"),
				Package_Name.to_string(),
			]);
		},

		_ => {
			Args.extend([String::from("--manifest-path"), Manifest]);

			if Target.is_empty() {
				Args.push(String::from("--lib"));
			} else {
				Args.extend([String::from("--test"), Target.to_string()]);
			}
		},
	}

	if !Check && !Filters.is_empty() {
		Args.push(String::from("--"));

		Args.extend(Filters.iter().cloned());
	}

	Execute(Program, &Args, LandRoot, DryRun)
}

/// Escape one literal vitest title for the `--testNamePattern` regular
/// expression and join several titles as one alternation.
pub fn Title_Pattern(Filters: &[String]) -> String {
	let mut Out: Vec<String> = Vec::new();

	for Filter in Filters {
		let mut Escaped = String::new();

		for Character in Filter.chars() {
			if matches!(
				Character,
				'\\' | '.'
					| '^'
					| '$'
					| '|'
					| '?'
					| '*'
					| '+'
					| '('
					| ')'
					| '['
					| ']'
					| '{'
					| '}'
			) {
				Escaped.push('\\');
			}

			Escaped.push(Character);
		}

		Out.push(Escaped);
	}

	Out.join("|")
}

/// The deterministic `pnpm exec vitest run` argument list for one selected
/// vitest suite and its selected titles.
pub fn Vitest_Arguments(
	Package_Dir: &str,

	Path: &str,

	Filters: &[String],
) -> Vec<String> {
	let Prefix = format!("{Package_Dir}/");

	let Relative = Path.strip_prefix(Prefix.as_str()).unwrap_or(Path);

	let mut Args: Vec<String> =
		vec![String::from("exec"), String::from("vitest"), String::from("run")];

	if !Relative.is_empty() {
		Args.push(Relative.to_string());
	}

	if !Filters.is_empty() {
		Args.push(String::from("--testNamePattern"));

		Args.push(Title_Pattern(Filters));
	}

	Args
}

/// Run one selected vitest suite (and its selected titles) in its package
/// directory.
///
/// # Errors
///
/// Returns `Err` when `pnpm` cannot be started or the suite fails.
pub fn Run_Vitest(
	LandRoot: &Path,

	Package_Dir: &str,

	Path: &str,

	Filters: &[String],

	DryRun: bool,
) -> ErrorResultType<()> {
	let Directory = LandRoot.join(Package_Dir);

	let Args = Vitest_Arguments(Package_Dir, Path, Filters);

	Execute("pnpm", &Args, &Directory, DryRun)
}

/// Type-check one selected script file or project directory.
///
/// # Errors
///
/// Returns `Err` when the shared tsrs checker cannot run or reports errors.
pub fn Run_TypeCheck(
	LandRoot: &Path,

	Path: &str,

	Fast: bool,

	SkipLibCheck: bool,

	DryRun: bool,
) -> ErrorResultType<()> {
	println!("  run\tTypeCheck {}\t{}", Path, LandRoot.display());

	if DryRun {
		return Ok(());
	}

	let Checked =
		::Generator::TypeCheck::Fn(&LandRoot.join(Path), Fast, SkipLibCheck)
			.map_err(RuntimeErrorEnum::Refused)?;

	for Each in &Checked.Body.Diagnostics {
		println!(
			"{}({},{}): {} {}: {}",
			Each.Body.Path,
			Each.Body.Line,
			Each.Body.Column,
			Each.Body.Severity,
			Each.Body.Code,
			Each.Body.Message
		);
	}

	println!(
		"TypeCheck: {} error(s), {} warning(s) [tsrs]",
		Checked.Body.Errors, Checked.Body.Warnings
	);

	match Checked.Body.Errors {
		0 => Ok(()),

		_ => {
			Err(RuntimeErrorEnum::Refused(format!(
				"{} type error(s)",
				Checked.Body.Errors
			)))
		},
	}
}

#[cfg(test)]
mod Tests {
	use super::Select_Program;

	#[test]
	fn Installed_Carnage_Is_Selected_And_Absent_Carnage_Falls_Back_To_Cargo() {
		assert_eq!("carnage", Select_Program(true));

		assert_eq!("cargo", Select_Program(false));
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Command;
