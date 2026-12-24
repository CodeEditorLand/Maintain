//! # Update::Planning::Plan: everything one update run decided, before it moves
//!
//! ## Contract
//!
//! - `Struct`: the mode, summary line, ordered actions, refusals and notes one
//!   update run decided.
//! - `MUST` take the mode from `Policy::Mode::Enum`, never a local mode list
//!   (mechanism: `Mode` field type).
//! - `MUST` hold every command and write in one ordered `Actions` list so a
//!   printed plan and an applied plan are the same list (mechanism: `Actions:
//!   Vec<Action::Enum>`).
//! - `MUST` carry every entry the pass saw and left alone as a
//!   `Refusal::Struct` with a reason, never as an absence (mechanism:
//!   `Refusals` field).
//!
//! ## Limits
//!
//! - Owns only the `Struct` shape; `Build` builds a plan, `Apply` carries it
//!   out, and `Action`, `Intent`, `Note`, `Outcome` and `Refusal` own their
//!   shapes.
//! - Does not enforce the order of actions beyond their position in `Actions`;
//!   `Apply` runs them in that order.

pub mod Model;

pub mod Run;

/// Everything one update run decided, in the order it decided it.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Which authority the plan was built under.
	pub Mode:Mode::Enum,

	/// The one line the verb prints above the actions.
	pub Summary:String,

	/// Every command and write, in the order they run.
	pub Actions:Vec<Action::Enum>,

	/// Every entry the pass saw and left alone, with the reason.
	pub Refusals:Vec<Refusal::Struct>,

	/// Everything a reader is owed that is not an action.
	pub Notes:Vec<Note::Struct>,
}

use crate::Policy::Mode;

use crate::Update::Planning::Plan::Model::{Action, Note, Refusal};
