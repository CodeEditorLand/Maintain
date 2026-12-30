//! # DeriveImplementation::Implementation::Path::Rest: the Rest source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `RestChannels`, `RestCommands`, `RestEvents`,
//!   `RestProxies`, `RestSchemas`, `RestServices`, `RestSurfaces`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Rest/RestChannels.rs"]
pub mod RestChannels;

#[path = "Rest/RestCommands.rs"]
pub mod RestCommands;

#[path = "Rest/RestEvents.rs"]
pub mod RestEvents;

#[path = "Rest/RestProxies.rs"]
pub mod RestProxies;

#[path = "Rest/RestSchemas.rs"]
pub mod RestSchemas;

#[path = "Rest/RestServices.rs"]
pub mod RestServices;

#[path = "Rest/RestSurfaces.rs"]
pub mod RestSurfaces;
