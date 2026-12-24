//! # Knowledge::Flow: claims, dispatch, ingest and publication
//!
//! Router for the flow children; each child owns its contract.

#[path = "Ask.rs"]
pub mod Ask;

#[path = "Claim.rs"]
pub mod Claim;

#[path = "Dispatch.rs"]
pub mod Dispatch;

#[path = "Duplicate.rs"]
pub mod Duplicate;

#[path = "Ingest.rs"]
pub mod Ingest;

#[path = "Publish.rs"]
pub mod Publish;
