//! # Derive::Implementation::Record::Table: the implementation source table records
//!
//! ## Contract
//!
//! - `Schema index`: declares `RestProxyRow`, `RestSurfaceRow`, `ReverseRow`,
//!   `SkyChannelRow`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Table/RestProxyRow.rs"]
pub mod RestProxyRow;

#[path = "Table/RestSurfaceRow.rs"]
pub mod RestSurfaceRow;

#[path = "Table/ReverseRow.rs"]
pub mod ReverseRow;

#[path = "Table/SkyChannelRow.rs"]
pub mod SkyChannelRow;
