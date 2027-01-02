//! # Build::Driver::Procedure::Settle: the names one procedure settles under: its label, port id, receipt prefix, short subject and scope phrase

/// The names one procedure settles under: its label, port id, receipt prefix,
/// short subject and scope phrase.
pub struct ProcedureSettle<'a> {
	/// The procedure label used in output and refusals (`export`, `infer`,
	/// `substitute`).
	pub Name: &'a str,

	/// The procedure port id (`Procedure/Export`, `Procedure/Infer`,
	/// `Procedure/Substitute`).
	pub Procedure: &'a str,

	/// The receipt id prefix (the profile name, `infer` or `substitute`).
	pub Receipt_Prefix: &'a str,

	/// The short subject named in the final refusal (profile name or service
	/// key).
	pub Subject: &'a str,

	/// The scope phrase named in each store failure (`profile <Name>` or the
	/// service key).
	pub Scope: &'a str,
}

use self::ProcedureSettle as Settle;
