//! # Validate::Check::Rest_CLI_Registry: fail closed on raw Rest verbs, unregistered Compile flags and prepublish drift
//!
//! ## Contract
//!
//! - `Check_Script(Text)` verifies
//!   `Element/Rest/Configuration/Source/prepublishOnly.sh` equals the
//!   `Rest::CLI::Parser::Registry::Render_Prepublish_Script::Fn()` projection and
//!   validates every `"$Rest" ...` command through
//!   `Rest::CLI::Parser::Registry::Validate_Invocation::Fn`.
//! - `Check_Source(Path, Text)` scans Maintain Rest invocation sources for raw
//!   Rest verb string literals and raw `--Flag` string literals; callers must
//!   use `Rest::CLI::Parser::Registry::{Command::Fn as Command, Verb::Struct as Verb}`.
//! - `Run(Options)` validates the Rest CLI registry itself, the prepublish
//!   script and the closed Maintain Rest invocation site list; any failure is a
//!   fail-closed Error row.
//!
//! ## Limits
//!
//! - Static text scan of the generated script and the closed Rest call site
//!   list; no compile or runtime probe.

/// Maintain sources that construct or label Rest CLI invocations.
pub const Rest_Call_Sites: &[&str] = &[
	"Element/Maintain/Configuration/Source/Build/Driver/Infer/Hook/Parse.rs",
	"Element/Maintain/Configuration/Source/Build/Driver/Infer/Hook/Project.rs",
	"Element/Maintain/Configuration/Source/Build/Driver/Infer/Support/Run_Rest.rs",
	"Element/Maintain/Configuration/Source/Build/Driver/Export/Hook/Compile.rs",
	"Element/Maintain/Configuration/Source/Build/Driver/CLI/Producer/Rest_Producer/ImplProducer.rs",
	"Element/Maintain/Configuration/Source/Build/Driver/CLI/Compile/Compile_Wind.rs",
	"Element/Maintain/Configuration/Source/Build/Driver/CLI/Compile/Compile_Cocoon.rs",
	"Element/Maintain/Configuration/Source/Build/Transaction/Bundle/Handoff/Ensure.rs",
	"Element/Maintain/Watch/Source/Verb.rs",
];

/// Generated prepublish script path relative to the Land root.
pub const Prepublish_Script: &str =
	"Element/Rest/Configuration/Source/prepublishOnly.sh";

/// Extracts Rust string literals outside line and block comments.
fn String_Literals(Text: &str) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let Chars: Vec<char> = Text.chars().collect();

	let mut Index = 0usize;

	let mut In_Block = false;

	while Index < Chars.len() {
		let Current = Chars[Index];

		if In_Block {
			if Current == '*' && Chars.get(Index + 1) == Some(&'/') {
				In_Block = false;

				Index += 2;

				continue;
			}

			Index += 1;

			continue;
		}

		if Current == '/' && Chars.get(Index + 1) == Some(&'/') {
			Index += 2;

			while Index < Chars.len() && Chars[Index] != '\n' {
				Index += 1;
			}

			continue;
		}

		if Current == '/' && Chars.get(Index + 1) == Some(&'*') {
			In_Block = true;

			Index += 2;

			continue;
		}

		if Current == '"' {
			Index += 1;

			let mut Literal = String::new();

			while Index < Chars.len() {
				let Each = Chars[Index];

				if Each == '\\' {
					if let Some(Next) = Chars.get(Index + 1) {
						Literal.push(*Next);

						Index += 2;

						continue;
					}
				}

				if Each == '"' {
					Index += 1;

					break;
				}

				Literal.push(Each);

				Index += 1;
			}

			Out.push(Literal);

			continue;
		}

		if Current == '\'' {
			if let Some(Next) = Chars.get(Index + 1) {
				if *Next == '\\' {
					let mut End = Index + 2;

					while End < Chars.len()
						&& End < Index + 8
						&& Chars[End] != '\''
					{
						End += 1;
					}

					if End < Chars.len() && Chars[End] == '\'' {
						Index = End + 1;

						continue;
					}
				} else if Chars.get(Index + 2) == Some(&'\'') {
					Index += 3;

					continue;
				}
			}

			Index += 1;

			continue;
		}

		Index += 1;
	}

	Out
}

/// Checks the generated prepublish script projection and every Rest command in
/// it.
pub fn Check_Script(Text: &str) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	let Normalized = Text.replace("\r\n", "\n");

	match Rest::CLI::Parser::Registry::Render_Prepublish_Script::Fn() {
		Ok(Expected) => {
			if Normalized != Expected {
				Errors.push(String::from("rest-cli-registry: prepublishOnly.sh is not the generated Rest CLI::Parser::Registry projection"));
			}
		},

		Err(Why) => {
			Errors.push(format!(
				"rest-cli-registry: cannot render prepublishOnly.sh: {Why}"
			))
		},
	}

	let mut Commands = 0usize;

	for Line in Normalized.lines() {
		let Trimmed = Line.trim();

		if !Trimmed.starts_with("\"$Rest\"") {
			continue;
		}

		Commands += 1;

		let Tokens: Vec<&str> = Trimmed.split_whitespace().collect();

		if Tokens.len() < 2 {
			Errors.push(String::from(
				"rest-cli-registry: malformed Rest command in prepublishOnly.sh",
			));

			continue;
		}

		let Verb = Tokens[1];

		let Args = &Tokens[2..];

		if let Err(Why) =
			Rest::CLI::Parser::Registry::Validate_Invocation::Fn(Verb, Args)
		{
			Errors.push(format!("rest-cli-registry: prepublishOnly.sh: {Why}"));
		}
	}

	if Commands == 0 {
		Errors.push(String::from(
			"rest-cli-registry: prepublishOnly.sh declares no Rest Compile command",
		));
	}

	Errors
}

/// Checks Maintain Rest invocation source text for raw Rest verbs and raw flag
/// literals.
pub fn Check_Source(Path: &str, Text: &str) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	let Verbs = Rest::CLI::Parser::Registry::Verb_Names::Fn();

	let Compile_Flags = Rest::CLI::Parser::Registry::Compile_Flag_Names::Fn();

	for Literal in String_Literals(Text) {
		if Verbs.contains(&Literal.as_str()) {
			Errors.push(format!(
				"rest-cli-registry: {Path}: raw Rest verb string `{Literal}`; use Rest::CLI::Parser::Registry::{Literal}"
			));
		}

		if let Some(Flag_Name) = Literal.strip_prefix("--") {
			if Compile_Flags.contains(&Flag_Name) {
				Errors.push(format!(
					"rest-cli-registry: {Path}: raw Rest Compile flag `{Literal}`; use Rest::CLI::Parser::Registry::Command"
				));
			} else {
				Errors.push(format!(
					"rest-cli-registry: {Path}: unregistered Rest flag string `{Literal}`; use Rest::CLI::Parser::Registry::Command"
				));
			}
		}
	}

	Errors
}

/// Runs the Rest CLI registry projection, prepublish script and Maintain
/// call-site gates.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("rest-cli-registry");

	let Findings = Rest::CLI::Parser::Registry::Validate::Fn();

	if Findings.is_empty() {
		Out.Pass("registry", "Rest CLI registry rows are structurally valid");
	} else {
		for Finding in Findings {
			Out.Error("registry", &Finding);
		}
	}

	let Script_Path = Root.join(Prepublish_Script);

	match std::fs::read_to_string(&Script_Path) {
		Ok(Text) => {
			let Errors = Check_Script(&Text);

			if Errors.is_empty() {
				Out.Pass("prepublish-script", "prepublishOnly.sh matches the Rest CLI registry projection and every Rest command validates");
			} else {
				for Error in Errors {
					Out.Error("prepublish-script", &Error);
				}
			}
		},

		Err(Why) => {
			Out.Error(
				"prepublish-script",
				&format!("cannot read {Prepublish_Script}: {Why}"),
			)
		},
	}

	let mut Call_Errors: Vec<String> = Vec::new();

	for Relative in Rest_Call_Sites {
		let Path = Root.join(Relative);

		match std::fs::read_to_string(&Path) {
			Ok(Text) => Call_Errors.extend(Check_Source(Relative, &Text)),

			Err(Why) => {
				Call_Errors.push(format!(
					"rest-cli-registry: cannot read {Relative}: {Why}"
				))
			},
		}
	}

	if Call_Errors.is_empty() {
		Out.Pass(
			"rest-callsites",
			&format!(
				"{} Maintain Rest call site(s) use the typed Rest CLI registry projection",
				Rest_Call_Sites.len()
			),
		);
	} else {
		for Error in Call_Errors {
			Out.Error("rest-callsites", &Error);
		}
	}

	Out
}

#[cfg(test)]
mod Test {
	use super::{Check_Script, Check_Source};

	#[test]
	fn PositiveControl_Generated_Script_And_Registered_Calls_Pass() {
		let Script = Rest::CLI::Parser::Registry::Render_Prepublish_Script::Fn()
			.expect("render script");

		assert!(Check_Script(&Script).is_empty());

		assert!(Check_Source("Sample.rs", "fn F() { let _ = Rest::CLI::Parser::Registry::Fact; let _ = Rest::CLI::Parser::Registry::Command(Rest::CLI::Parser::Registry::Compile, &[]); }").is_empty());
	}

	#[test]
	fn NegativeControl_Unregistered_Compile_Flag_And_Raw_Rest_Verb_Are_Rejected()
	 {
		let Script = Rest::CLI::Parser::Registry::Render_Prepublish_Script::Fn()
			.expect("render script");

		let Bad_Flag = Script.replace("--Parallel", "--Unregistered");

		assert!(!Check_Script(&Bad_Flag).is_empty());

		let Bad_Verb = Script.replace(" Compile ", " CompileX ");

		assert!(!Check_Script(&Bad_Verb).is_empty());

		assert!(
			!Check_Source("Sample.rs", "fn F() { let _ = \"Fact\"; }")
				.is_empty()
		);

		assert!(
			!Check_Source("Sample.rs", "fn F() { let _ = \"--Input\"; }")
				.is_empty()
		);

		assert!(
			!Check_Source(
				"Sample.rs",
				"fn F() { let _ = \"--Unregistered\"; }"
			)
			.is_empty()
		);

		assert!(
			Check_Source(
				"Sample.rs",
				"// \"Fact\" and \"--Input\" in comments are ignored"
			)
			.is_empty()
		);
	}
}

use ::ValidateModel::{Options, Report};