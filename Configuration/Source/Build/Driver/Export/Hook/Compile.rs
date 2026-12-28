//! # Build::Driver::Export::Hook::Compile: The `compile` hook: run `Rest server` with the profile environment, then

/// The `compile` hook: run `Rest server` with the profile environment, then
/// resolve the `Rest/Tree` junction against the store.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	let Pairs:Vec<(&str, &str)> = Context
		.Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	let Code = M!((crate::Runtime::Command::Stream::Fn(
		&Context.Rest,

		&[Rest::CLI::Parser::Registry::Server],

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
			Command:format!("{} server", Context.Rest),

			Digest:Projective::File::Digest_Of::Fn(&format!(
				"compile|store-absent|{Variant}"
			)),

			Gate:String::from("store absent (R17): junction not checked"),

			Receipt:String::new(),
		});
	}

	let Digest = crate::Build::Driver::CLI::Producer::Require_Closed::Fn(
		&Context.Knowledge,

		Variant,

		"compile",
	)?;

	Ok(Outcome {
		Command:format!("{} server", Context.Rest),

		Digest,

		Gate:String::from("junction Rest/Tree closed"),

		Receipt:String::new(),
	})
}

use std::{collections::HashMap, path::PathBuf};

use crate::Build::Driver::{
	Export::{
		Bundle::{
			Bundle_Path::Fn as Bundle_Path,
			Distribution_Configured::Fn as Distribution_Configured,
			Find_App::Fn as Find_App,
			Find_Files::Fn as Find_Files,
			NonEmpty::Fn as NonEmpty,
			Tier::Fn as Tier,
		},
		Contract::Context::Struct as Context,
		Distribution::{
			Updater_Manifest::Fn as Updater_Manifest,
			Verify_Command::Fn as Verify_Command,
			Verify_Distribution::Fn as Verify_Distribution,
		},
		Hook::{
			Build::Fn as Build,
			Derive::Fn as Derive,
			Package::Fn as Package,
			Resolve::Fn as Resolve,
			Settle::Fn as Settle,
			Stage::Fn as Stage,
			Verify::Fn as Verify,
		},
		Pipeline::{Handler_For::Fn as Handler_For, Run::Fn as Run},
		Store::{
			Absent::Fn as Absent,
			Locked::Fn as Locked,
			Refresh_Derived::Fn as Refresh_Derived,
			Refresh_Store::Fn as Refresh_Store,
			Retry::Fn as Retry,
		},
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};

use self::Fn as Compile;
