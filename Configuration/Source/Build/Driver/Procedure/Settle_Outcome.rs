//! # Build::Driver::Procedure::Settle_Outcome: The `settle` hook every procedure shares: digest the settle over `Key` and

use std::path::Path;
use crate::Runtime::Error::Enum;

use self::Fn as Settle_Outcome;
use crate::Build::Driver::Procedure::Outcome::Struct as Outcome;
use crate::Build::Driver::Procedure::Handler::Type as Handler;
use crate::Build::Driver::Procedure::Verify::Fn as Verify;
use crate::Build::Driver::Procedure::Settle::Struct as Settle;
use crate::Build::Driver::Procedure::Run::Fn as Run;
use crate::Build::Driver::Procedure::Finish::Fn as Finish;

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
