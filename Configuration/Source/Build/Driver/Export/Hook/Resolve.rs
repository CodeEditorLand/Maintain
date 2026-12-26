//! # Build::Driver::Export::Hook::Resolve: The `resolve` hook: digest the constraint row and name its command and

/// The `resolve` hook: digest the constraint row and name its command and
/// gate.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	let Digest = Projective::File::Digest_Of::Fn(&format!(
		"{}|{}|{}",

		Context.Constraint.Host,

		Context.Constraint.Required.join(","),

		Context.Constraint.Forbidden.join(","),
	));

	Ok(Outcome {
		Command:String::from("Constraint::From"),

		Digest,

		Gate:String::from("cargo test -p Store --test Constraint"),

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
			Compile::Fn as Compile,
			Derive::Fn as Derive,
			Package::Fn as Package,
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

use self::Fn as Resolve;
