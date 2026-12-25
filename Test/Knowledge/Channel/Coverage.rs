//! # Test::Knowledge::Channel::Coverage: Coverage cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `SkyChannels_Coverage`,
//!   `Sky_Live_Caller_Provenance`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Coverage/SkyChannels_Coverage.rs"]
pub mod SkyChannels_Coverage;

#[path = "Coverage/Sky_Live_Caller_Provenance.rs"]
pub mod Sky_Live_Caller_Provenance;
