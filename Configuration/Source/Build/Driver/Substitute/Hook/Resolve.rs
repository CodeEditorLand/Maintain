//! # Build::Driver::Substitute::Hook::Resolve: The `resolve` hook: digest the service row with its boundary holes and

/// The `resolve` hook: digest the service row with its boundary holes and
/// consumer mix.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	let Total:usize = Context.Consumers.values().sum();

	Ok(Outcome {
		Command:String::from("Store::Contract::Service::Read"),

		Digest:Projective::File::Digest_Of::Fn(&format!(
			"resolve|{}|{}|{}|{}",

			Context.Service, Context.Side, Context.Holes, Total
		)),

		Gate:String::from("service declared"),

		Receipt:String::new(),
	})
}

use crate::Build::Driver::{
	Procedure::{
		Outcome::ProcedureOutcomeRow as Outcome,
	},
	Substitute::{
		Contract::{
			Context::ContractContextRowType as Context,
		},
		Hook::{
			Contract::Fn as Contract,
		},
	},
};

use self::Fn as Resolve;
