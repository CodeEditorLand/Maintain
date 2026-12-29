//! # Build::Driver::Procedure::Settle: The names one procedure settles under: its label, port id, receipt prefix,

/// The names one procedure settles under: its label, port id, receipt prefix,
/// short subject and scope phrase.
pub struct Struct<'a> {
	/// The procedure label used in output and refusals (`export`, `infer`,
	/// `substitute`).
	pub Name:&'a str,

	/// The procedure port id (`Procedure/Export`, `Procedure/Infer`,
	/// `Procedure/Substitute`).
	pub Procedure:&'a str,

	/// The receipt id prefix (the profile name, `infer` or `substitute`).
	pub Receipt_Prefix:&'a str,

	/// The short subject named in the final refusal (profile name or service
	/// key).
	pub Subject:&'a str,

	/// The scope phrase named in each store failure (`profile <Name>` or the
	/// service key).
	pub Scope:&'a str,
}

use std::path::Path;

use ::Generator::Runtime::Error::Enum;
use crate::{
	Build::Driver::Procedure::{
		Finish::Fn as Finish,
		Handler::Type as Handler,
		Outcome::Struct as Outcome,
		Run::Fn as Run,
		Settle_Outcome::Fn as Settle_Outcome,
		Verify::Fn as Verify,
	},
};
use self::Struct as Settle;
