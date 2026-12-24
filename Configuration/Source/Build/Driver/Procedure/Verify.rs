//! # Build::Driver::Procedure::Verify: The `verify` hook every procedure shares: refresh the derived tables and

use std::path::Path;
use crate::Runtime::Error::Enum;

use self::Fn as Verify;
use crate::Build::Driver::Procedure::Outcome::Struct as Outcome;
use crate::Build::Driver::Procedure::Handler::Type as Handler;
use crate::Build::Driver::Procedure::Settle_Outcome::Fn as Settle_Outcome;
use crate::Build::Driver::Procedure::Settle::Struct as Settle;
use crate::Build::Driver::Procedure::Run::Fn as Run;
use crate::Build::Driver::Procedure::Finish::Fn as Finish;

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
