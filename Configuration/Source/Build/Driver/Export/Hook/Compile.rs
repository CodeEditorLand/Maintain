//! # Build::Driver::Export::Hook::Compile: the `compile` hook: run `Rest server` with the profile environment, then resolve the `Rest/Tree` junction against the store

/// The `compile` hook: run `Rest server` with the profile environment, then
/// resolve the `Rest/Tree` junction against the store.
pub(crate) fn Fn(Context: &Context) -> Result<Outcome, String> {
	let Pairs: Vec<(&str, &str)> = Context
		.Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	let Code = M!((::Runtime::Command::Stream::Fn(
		&Context.Rest,

		&[Rest::CLI::Parser::Registry::Server::Const],

		&Context.Root.join("Element/Rest"),

		&Pairs,
	)) |> Context("Rest server could not run"))?;

	if Code != 0 {
		return Err(format!("Rest server exited {Code}"));
	}

	let Variant = Context
		.Environment
		.get("Product")
		.map(|Value| Value.as_str())
		.unwrap_or("");

	// R17: with `Knowledge.redb` absent there is no junction to resolve; the
	// Rest server still ran, so report the step with an explicit note.
	if Absent(&Context.Knowledge) {
		println!("note: compile store absent; Rest/Tree junction not checked");

		return Ok(Outcome {
			Command: format!(
				"{} {}",
				Context.Rest,
				Rest::CLI::Parser::Registry::Server::Const
			),

			Digest: Projective::File::Digest_Of::Fn(&format!(
				"compile|store-absent|{Variant}"
			)),

			Gate: String::from("store absent (R17): junction not checked"),

			Receipt: String::new(),
		});
	}

	let Digest = crate::Build::Driver::CLI::Producer::Require_Closed::Fn(
		&Context.Knowledge,
		Variant,
		"compile",
	)?;

	Ok(Outcome {
		Command: format!(
			"{} {}",
			Context.Rest,
			Rest::CLI::Parser::Registry::Server::Const
		),

		Digest,

		Gate: String::from("junction Rest/Tree closed"),

		Receipt: String::new(),
	})
}

use crate::Build::Driver::{
	Export::{
		Contract::Context::ContractContextRowType as Context,
		Hook::Build::Fn as Build,
		Store::Absent::Fn as Absent,
	},
	Procedure::Outcome::ProcedureOutcomeRow as Outcome,
};
use self::Fn as Compile;