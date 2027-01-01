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

	let Digest = crate::Build::Driver::CLI::Producer::Require_Closed::Fn(
		&Context.Knowledge,

		"",

		"stage",
	)?;

	Ok(Outcome {
		Command:String::from("junction Rest/Tree"),

		Digest,

		Gate:String::from("Rest/Tree closed"),

		Receipt:String::new(),
	})
}

use crate::Build::Driver::{
	Export::{
		Contract::Context::ContractContextRowType as Context,
		Hook::{
			Build::Fn as Build,
		},
		Store::{
			Absent::Fn as Absent,
		},
	},
	Procedure::{
		Outcome::ProcedureOutcomeRow as Outcome,
	},
};

use self::Fn as Stage;
