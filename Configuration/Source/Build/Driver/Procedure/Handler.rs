//! # Build::Driver::Procedure::Handler: One hook handler: a pure function of the run context.

use std::path::Path;
use crate::Runtime::Error::Enum;

use self::Type as Handler;
use crate::Build::Driver::Procedure::Outcome::Struct as Outcome;
use crate::Build::Driver::Procedure::Verify::Fn as Verify;
use crate::Build::Driver::Procedure::Settle_Outcome::Fn as Settle_Outcome;
use crate::Build::Driver::Procedure::Settle::Struct as Settle;
use crate::Build::Driver::Procedure::Run::Fn as Run;
use crate::Build::Driver::Procedure::Finish::Fn as Finish;

/// One hook handler: a pure function of the run context.
pub type Type<Context> = fn(&Context) -> Result<Outcome, String>;
