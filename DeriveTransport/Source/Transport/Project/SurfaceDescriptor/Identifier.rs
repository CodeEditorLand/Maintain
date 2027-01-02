//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Identifier: split and prefix helpers for source row ids
//!
//! ## Contract
//!
//! - `SplitID`: split a source row id at its last `/` into shape and member.
//! - `ShapePrefix`: leading `/` segment of a source row id.
//!
//! ## Limits
//!
//! - String splitting only; it does not validate row ids.

#[path = "Identifier/ShapePrefix.rs"]
pub mod ShapePrefix;

#[path = "Identifier/SplitID.rs"]
pub mod SplitID;
