//! # Derive::Implementation::Path::Rest: the Rest source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `RestChannels`, `RestEvents`, `RestProxies`, `RestSchemas`, `RestServices`, `RestSurfaces`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod RestChannels;

pub mod RestEvents;

pub mod RestProxies;

pub mod RestSchemas;

pub mod RestServices;

pub mod RestSurfaces;
