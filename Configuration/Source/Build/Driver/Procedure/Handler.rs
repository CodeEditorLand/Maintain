//! # Build::Driver::Procedure::Handler: One hook handler: a pure function of the run context.

/// One hook handler: a pure function of the run context.
pub type Type<Context> = fn(&Context) -> Result<Outcome, String>;

use std::path::Path;

use ::Generator::Runtime::Error::Enum;
use crate::{
	Build::Driver::Procedure::{
		Finish::Fn as Finish,
		Outcome::Struct as Outcome,
		Run::Fn as Run,
		Settle::Struct as Settle,
		Settle_Outcome::Fn as Settle_Outcome,
		Verify::Fn as Verify,
	},
};
use self::Type as Handler;
