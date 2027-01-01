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

use self::Fn as Resolve;
