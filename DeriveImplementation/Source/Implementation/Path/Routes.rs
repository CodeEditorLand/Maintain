//! # DeriveImplementation::Implementation::Path::Routes: the route table source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `VineRoute`, `WindChannel`, `WindRoute`,
//!   `WindSkyEvent`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Routes/VineRoute.rs"]
pub mod VineRoute;

#[path = "Routes/WindChannel.rs"]
pub mod WindChannel;

#[path = "Routes/WindRoute.rs"]
pub mod WindRoute;

#[path = "Routes/WindSkyEvent.rs"]
pub mod WindSkyEvent;
