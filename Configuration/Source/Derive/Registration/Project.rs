//! # Derive::Registration::Project: the registration record
//!
//! ## What this is
//!
//! The schema identity for one service registration.
//!
//! ## Why it exists
//!
//! A registration is a durable architectural fact about the upstream, not a
//! fact about one construction: it survives a rebuild and can be compared
//! across revisions, which is what makes an intervention at this boundary
//! checkable.
//!
//! ## What it refuses
//!
//! - A second registration vocabulary: `registerSingleton` is the shape read
//!   here; other registration forms are separate records with their own schema.

pub mod Service;

pub mod Receipt;

/// The record schema these values are written against.
pub const SCHEMA:&str = "Land.Registration.Service/0";
