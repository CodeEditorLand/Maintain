//! # Derive::Transport::Extract::Record::Registry: The HandlerRegistry document.
//!
//! ## Contract
//!
//! - `Struct`: the HandlerRegistry document.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Extract::Record`; the parent module owns
//!   the shared contract.

use crate::Derive::Transport::Extract::Record::Handler::Struct as Handler;

/// The HandlerRegistry document.
#[derive(Debug, Clone, serde::Deserialize)]
pub(crate) struct Struct {
	/// The handler rows.
	pub(crate) Handlers:Vec<Handler>,
}
