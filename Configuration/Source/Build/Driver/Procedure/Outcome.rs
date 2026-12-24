//! # Build::Driver::Procedure::Outcome: What one hook produced: the step's digest, command, gate and receipt id.

use std::path::Path;
use crate::Runtime::Error::Enum;

use self::Struct as Outcome;
use crate::Build::Driver::Procedure::Handler::Type as Handler;
use crate::Build::Driver::Procedure::Verify::Fn as Verify;
use crate::Build::Driver::Procedure::Settle_Outcome::Fn as Settle_Outcome;
use crate::Build::Driver::Procedure::Settle::Struct as Settle;
use crate::Build::Driver::Procedure::Run::Fn as Run;
use crate::Build::Driver::Procedure::Finish::Fn as Finish;

/// What one hook produced: the step's digest, command, gate and receipt id.
pub struct Struct {
	/// The digest of what the hook produced.
	pub Digest:String,

	/// The command that produced it.
	pub Command:String,

	/// The gate that judged it.
	pub Gate:String,

	/// The receipt id, empty until settle.
	pub Receipt:String,
}
