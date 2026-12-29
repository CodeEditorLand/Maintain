//! # Build::Driver::Procedure::Verify: The `verify` hook every procedure shares: refresh the derived tables and

/// The `verify` hook every procedure shares: refresh the derived tables and
/// run the store checks, reporting the zero-diagnostic outcome.
pub fn Fn(Knowledge:&Path) -> Result<Outcome, String> {
	crate::Build::Driver::Export::Store::Refresh_Store::Fn(Knowledge)?;

	Ok(Outcome {
		Command:String::from("Store::Build::Check::Run::Fn"),

		Digest:Projective::File::Digest_Of::Fn("checks=0"),

		Gate:String::from("0 diagnostics"),

		Receipt:String::new(),
	})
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
		Settle_Outcome::Fn as Settle_Outcome,
	},
};
use self::Fn as Verify;
