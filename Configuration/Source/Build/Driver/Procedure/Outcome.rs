//! # Build::Driver::Procedure::Outcome: What one hook produced: the step's digest, command, gate and receipt id.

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

use std::path::Path;

use ::Generator::Runtime::Error::Enum;
use crate::{
	Build::Driver::Procedure::{
		Finish::Fn as Finish,
		Handler::Type as Handler,
		Run::Fn as Run,
		Settle::Struct as Settle,
		Settle_Outcome::Fn as Settle_Outcome,
		Verify::Fn as Verify,
	},
};
use self::Struct as Outcome;
