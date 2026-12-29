//! # Derive::Implementation::Path::Cocoon: the Cocoon source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `CocoonRoute`, `MainContext`, `Relay`,
//!   `ReversePolicy`, `ReverseRoutes`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cocoon/CocoonRoute.rs"]
pub mod CocoonRoute;

#[path = "Cocoon/MainContext.rs"]
pub mod MainContext;

#[path = "Cocoon/Relay.rs"]
pub mod Relay;

#[path = "Cocoon/ReversePolicy.rs"]
pub mod ReversePolicy;

#[path = "Cocoon/ReverseRoutes.rs"]
pub mod ReverseRoutes;
