//! # DeriveChannel::Channel::Project::Call: a variant used at a call site
//!
//! ## Contract
//!
//! - `ProjectCall`: one `SkyEvent::Enum::<Variant>.AsStr()` call site, carrying
//!   the variant name and the enclosing function.
//! - `MUST NOT` store a wire string: the record exists because the call site
//!   does not spell one (mechanism: type has no wire field).
//! - Refuses a guessed owner: `Function` is the enclosing item, not a caller
//!   (mechanism: `Extract::Call::Fn` walks functions and methods only).
//!
//! ## Limits
//!
//! - Does not join the variant to a wire name; `Channel::Extract::Closure::Fn`
//!   owns that join.
//! - Does not record the call's span or arguments.

/// One use of an event variant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectCall {
	/// The variant the call site names.
	pub Variant: String,

	/// The function that contains the call.
	pub Function: String,
}

/// Validates one ProjectCall row: Variant is required.
pub fn Validate_ProjectCall(Body: &ProjectCall) -> Result<(), String> {
	if Body.Variant.trim().is_empty() {
		return Err(String::from(
			"DeriveChannelProjectCall: Variant is required",
		));
	}

	Ok(())
}

// Canonical DeriveChannelProjectCall Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectCallKind,
	"DeriveChannelProjectCall",
	ProjectCall,
	Columns = ["Variant", "Function"],
	Validate = Validate_ProjectCall
);

/// Canonical Container row for one ProjectCall.
pub type ProjectCallContainer = Carrier::Row<ProjectCallKind>;

impl ProjectCall {
	/// Wraps this ProjectCall row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectCallContainer {
		ProjectCallContainer::From_Body(
			format!("DeriveChannelProjectCall:{}", self.Variant),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
