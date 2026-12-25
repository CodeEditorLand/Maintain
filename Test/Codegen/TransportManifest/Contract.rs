//! # Test::Codegen::TransportManifest::Contract: Contract cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ChannelServer_Covered`, `Effect_Claims_Covered`,
//!   `Rest_Facts_Classified`, `Water_Vine_MainContext_Covered`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Contract/ChannelServer_Covered.rs"]
pub mod ChannelServer_Covered;

#[path = "Contract/Effect_Claims_Covered.rs"]
pub mod Effect_Claims_Covered;

#[path = "Contract/Rest_Facts_Classified.rs"]
pub mod Rest_Facts_Classified;

#[path = "Contract/Water_Vine_MainContext_Covered.rs"]
pub mod Water_Vine_MainContext_Covered;
