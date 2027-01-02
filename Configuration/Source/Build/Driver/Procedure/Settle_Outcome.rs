//! # Build::Driver::Procedure::Settle_Outcome: the `settle` hook every procedure shares: digest the settle over `Key` and name `Command` and its gate

/// The `settle` hook every procedure shares: digest the settle over `Key` and
/// name `Command` and its gate.
pub fn Fn(Command: &str, Key: &str) -> Outcome {
	Outcome {
		Command: String::from(Command),

		Digest: Projective::File::Digest_Of::Fn(&format!("settle|{Key}")),

		Gate: String::from("Every_Settled_Step_Has_A_Receipt"),

		Receipt: String::new(),
	}
}

use crate::Build::Driver::Procedure::Outcome::ProcedureOutcomeRow as Outcome;
use self::Fn as Settle_Outcome;
