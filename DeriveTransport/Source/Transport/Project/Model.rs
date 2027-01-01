//! # DeriveTransport::Transport::Project::Model: The derived transport manifest.
//!
//! ## Contract
//!
//! - `ProjectModelRow`: the derived transport manifest.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Project`; the parent module owns
//!   the shared contract.

/// The derived transport manifest.
#[derive(Debug, Clone)]
pub struct ProjectModelRow {
	/// Every manifest entry row, in declaration order.
	pub Entries: Vec<Entry>,

	/// Every manifest channel row, in declaration order.
	pub Channels: Vec<Channel>,

	/// Every source row that is not a manifest row, sorted by source then id.
	pub Classified: Vec<Classified>,
}

use Common::Transport::Manifest::Entry::{Channel, Entry};

use crate::Transport::Project::Classified::Row as Classified;
