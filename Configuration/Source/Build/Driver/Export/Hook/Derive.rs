//! # Build::Driver::Export::Hook::Derive: The `derive` hook: digest the selection row and name its command and gate.

/// The `derive` hook: digest the selection row and name its command and gate.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	let Digest = Projective::File::Digest_Of::Fn(&format!(
		"{}|{}",

		Context.Selection.Composition, Context.Selection.Host,
	));

	Ok(Outcome {
		Command:String::from("Selection::Derive"),

		Digest,

		Gate:String::from("cargo test -p Store --test Selection"),

		Receipt:String::new(),
	})
}

use crate::Build::Driver::{
	Export::{
		Contract::Context::ContractContextRowType as Context,
		Hook::{
			Build::Fn as Build,
		},
	},
	Procedure::{
		Outcome::ProcedureOutcomeRow as Outcome,
	},
};

use self::Fn as Derive;
