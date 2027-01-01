//! # Update::Planning::Plan::Model::Note: something a reader is owed that is not an action
//!
//! ## Contract
//!
//! - `ModelNote`: one line of a plan that is neither a command nor a write.
//! - `MUST` name its subject in `Text` (mechanism: single `String` field filled
//!   by the planner).
//!
//! ## Limits
//!
//! - Never carried out; nothing here can move a file.
//! - Does not judge the mode; it reports what the mode means.
//! - Nothing at this level: declaration file; `Build` fills `Text`.

/// Something a reader is owed that is not an action.
#[derive(Debug, Clone)]
pub struct ModelNote {

	/// The one line the plan prints for this note.
	pub Text:String,
}
