//! # Derive::Registration::Project: the registration record
//!
//! ## Contract
//!
//! - `Schema`: the record schema string `"Land.Registration.Service/0"` these
//!   values are written against.
//! - `Schema index`: declares `Service` (one registration) and `Receipt` (the
//!   extraction counts).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Service` and `Receipt` own the
//!   records.
//! - Does not read other registration forms; `Extract` reads
//!   `registerSingleton` and `services.set` into `Service`.
//!
//! Because: a registration is a durable architectural fact about the upstream,
//! not one construction, so it survives a rebuild and can be compared across
//! revisions.
//!
//! Schema index: `Project` declares the registration records.

#[path = "Project/Service.rs"]
pub mod Service;

#[path = "Project/Receipt.rs"]
pub mod Receipt;

/// The record schema these values are written against.
pub const Schema: &str = "Land.Registration.Service/0";
