//! # Build::Driver::Procedure::Settle: The names one procedure settles under: its label, port id, receipt prefix,

use std::path::Path;
use crate::Runtime::Error::Enum;

use self::Struct as Settle;
use crate::Build::Driver::Procedure::Outcome::Struct as Outcome;
use crate::Build::Driver::Procedure::Handler::Type as Handler;
use crate::Build::Driver::Procedure::Verify::Fn as Verify;
use crate::Build::Driver::Procedure::Settle_Outcome::Fn as Settle_Outcome;
use crate::Build::Driver::Procedure::Run::Fn as Run;
use crate::Build::Driver::Procedure::Finish::Fn as Finish;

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
