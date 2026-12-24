//! # Build::Driver::Export::Hook::Compile: The `compile` hook: run `Rest server` with the profile environment, then

/// The `compile` hook: run `Rest server` with the profile environment, then
/// resolve the `Rest/Tree` junction against the store.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {
	let Pairs:Vec<(&str, &str)> = Context
		.Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	let Code = crate::Runtime::Command::Stream::Fn(
		&Context.Rest,
		&["Server"],
		&Context.Root.join("Element/Rest"),
		&Pairs,
	)
	.map_err(|Cause| format!("Rest server could not run: {Cause}"))?;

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

	let Need = Store::Runtime::Poll::Need::Struct { From:"Rest", Kind:"Tree", Variant };

	let One = Store::Runtime::Junction::Fn(&Context.Knowledge, &Need)?;

	if One.State != Store::Runtime::Junction::State::Enum::Closed {
		return Err(format!(
			"Rest/Tree not closed after compile: {}",
			One.Sentence()
		));
	}

	Ok(Outcome {
		Command:format!("{} server", Context.Rest),

		Digest:M!(One.Digest |> Default),

		Gate:String::from("junction Rest/Tree closed"),

		Receipt:String::new(),
	})
}

use std::{collections::HashMap, path::PathBuf};
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Compile;
use crate::Build::Driver::Export::Contract::Context::Struct as Context;
use crate::Build::Driver::Export::Hook::Resolve::Fn as Resolve;
use crate::Build::Driver::Export::Hook::Derive::Fn as Derive;
use crate::Build::Driver::Export::Hook::Stage::Fn as Stage;
use crate::Build::Driver::Export::Hook::Build::Fn as Build;
use crate::Build::Driver::Export::Hook::Package::Fn as Package;
use crate::Build::Driver::Export::Bundle::NonEmpty::Fn as NonEmpty;
use crate::Build::Driver::Export::Bundle::Distribution_Configured::Fn as Distribution_Configured;
use crate::Build::Driver::Export::Bundle::Tier::Fn as Tier;
use crate::Build::Driver::Export::Bundle::Bundle_Path::Fn as Bundle_Path;
use crate::Build::Driver::Export::Bundle::Find_App::Fn as Find_App;
use crate::Build::Driver::Export::Bundle::Find_Files::Fn as Find_Files;
use crate::Build::Driver::Export::Distribution::Verify_Command::Fn as Verify_Command;
use crate::Build::Driver::Export::Distribution::Updater_Manifest::Fn as Updater_Manifest;
use crate::Build::Driver::Export::Distribution::Verify_Distribution::Fn as Verify_Distribution;
use crate::Build::Driver::Export::Store::Locked::Fn as Locked;
use crate::Build::Driver::Export::Store::Retry::Fn as Retry;
use crate::Build::Driver::Export::Store::Absent::Fn as Absent;
use crate::Build::Driver::Export::Store::Refresh_Derived::Fn as Refresh_Derived;
use crate::Build::Driver::Export::Store::Refresh_Store::Fn as Refresh_Store;
use crate::Build::Driver::Export::Hook::Verify::Fn as Verify;
use crate::Build::Driver::Export::Hook::Settle::Fn as Settle;
use crate::Build::Driver::Export::Pipeline::Handler_For::Fn as Handler_For;
use crate::Build::Driver::Export::Pipeline::Run::Fn as Run;
