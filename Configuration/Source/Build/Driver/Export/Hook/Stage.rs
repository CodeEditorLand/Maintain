//! # Build::Driver::Export::Hook::Stage: The `stage` hook: resolve the `Rest/Tree` junction against the store.

/// The `stage` hook: resolve the `Rest/Tree` junction against the store.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	// R17: no store, no junction to resolve.
	if Absent(&Context.Knowledge) {
		println!("note: stage store absent; Rest/Tree junction not checked");

		return Ok(Outcome {
			Command:String::from("junction Rest/Tree"),

			Digest:Projective::File::Digest_Of::Fn("stage|store-absent"),

			Gate:String::from("store absent (R17): junction not checked"),

			Receipt:String::new(),
		});
	}

	let Need = Store::Runtime::Poll::Need::Struct {
		From:"Rest",

		Kind:"Tree",

		Variant:"",
	};

	let One = Store::Runtime::Junction::Fn(&Context.Knowledge, &Need)?;

	if One.State != Store::Runtime::Junction::State::Enum::Closed {
		return Err(format!(
			"Rest/Tree not closed after stage: {}",

			One.Sentence()
		));
	}

	Ok(Outcome {
		Command:String::from("junction Rest/Tree"),

		Digest:M!(One.Digest |> Default),

		Gate:String::from("Rest/Tree closed"),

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
			Resolve::Fn as Resolve,
			Settle::Fn as Settle,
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

use self::Fn as Stage;
