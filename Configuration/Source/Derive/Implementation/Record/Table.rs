//! # Derive::Implementation::Record::Table: the implementation source table records
//!
//! ## Contract
//!
//! - `Schema index`: declares `HandlerEntry`, `Registry`, `RestProxyRow`, `RestSurfaceRow`, `ReverseRow`, `SkyChannelRow`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod HandlerEntry;

pub mod Registry;

pub mod RestProxyRow;

pub mod RestSurfaceRow;

pub mod ReverseRow;

pub mod SkyChannelRow;
