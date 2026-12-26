//! # Derive::Implementation::Record::Table::SkyChannelRow: One generated Sky channel row.
//!
//! ## Contract
//!
//! - `Struct`: One generated Sky channel row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::Table`; the parent module
//!   owns the shared contract.

/// One generated Sky channel row.
#[derive(Deserialize)]
pub(crate) struct Struct {

	/// The channel name.
	pub(crate) Name:String,

	/// Whether Sky installs a listener.
	pub(crate) ListenedFromSky:bool,
}

use serde::{Deserialize, Serialize};
