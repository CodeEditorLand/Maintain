//! # Test::Codegen::TransportManifest::Contract: Contract cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ChannelServer_Covered`, `ChatAI_Policy_Covered`,
//!   `Command_Dispatch_Covered`, `Effect_Claims_Covered`,
//!   `Protocol_MainThread_Covered`, `Rest_Facts_Classified`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Contract/ChannelServer_Covered.rs"]
pub mod ChannelServer_Covered;

#[path = "Contract/ChatAI_Policy_Covered.rs"]
pub mod ChatAI_Policy_Covered;

#[path = "Contract/Command_Dispatch_Covered.rs"]
pub mod Command_Dispatch_Covered;

#[path = "Contract/Effect_Claims_Covered.rs"]
pub mod Effect_Claims_Covered;

#[path = "Contract/Rest_Facts_Classified.rs"]
pub mod Rest_Facts_Classified;

#[path = "Contract/Protocol_MainThread_Covered.rs"]
pub mod Protocol_MainThread_Covered;
