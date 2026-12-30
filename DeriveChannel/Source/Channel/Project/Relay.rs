//! # DeriveChannel::Channel::Project::Relay: a channel forwarded to a DOM event
//!
//! ## Contract
//!
//! - `Struct`: one relay pair: the Tauri event channel `Source` and the DOM
//!   event `Target` it is re-dispatched as.
//! - `MUST NOT` represent a request-completing handler: a relay is a forward
//!   (mechanism: type has no handler or request field).
//!
//! ## Limits
//!
//! - Does not verify that `Target` was read from the table rather than
//!   inferred; `Extract::Relay::Fn` reads top-level array pairs.
//! - Does not represent a registration or a handler.

/// One channel relay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The Tauri event channel.
	pub Source:String,

	/// The DOM event it is forwarded to.
	pub Target:String,
}

use serde::{Deserialize, Serialize};
