//! # Build::Driver::Procedure::Settle_Outcome: The `settle` hook every procedure shares: digest the settle over `Key` and

/// The `settle` hook every procedure shares: digest the settle over `Key` and
/// name `Command` and its gate.
pub fn Fn(Command:&str, Key:&str) -> Outcome {
	Outcome {
		Command:String::from(Command),

		Digest:Projective::File::Digest_Of::Fn(&format!("settle|{Key}")),

		Gate:String::from("Every_Settled_Step_Has_A_Receipt"),

		Receipt:String::new(),
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::Enum;
use crate::{
	Build::Driver::Procedure::{
		Finish::Fn as Finish,
		Handler::Type as Handler,
		Outcome::Struct as Outcome,
		Run::Fn as Run,
		Settle::Struct as Settle,
		Verify::Fn as Verify,
	},
};
use self::Fn as Settle_Outcome;
