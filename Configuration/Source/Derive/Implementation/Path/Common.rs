//! # Derive::Implementation::Path::Common: the Common source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `Channel`, `CommonDTO`, `SkyEvent`, `SkyChannels`, `StoreVocabulary`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Channel;

pub mod CommonDTO;

pub mod SkyEvent;

pub mod SkyChannels;

pub mod StoreVocabulary;
