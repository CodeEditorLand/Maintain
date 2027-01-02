//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Row: base SurfaceDescriptor row builders
//!
//! ## Contract
//!
//! - `Base`: one base descriptor row with the shared defaults.
//! - `VSCodeAPI`: one canonical ExtensionAPI/VSCodeAPI row for a declared API
//!   endpoint.
//!
//! ## Limits
//!
//! - Row construction only; callers set the family-specific fields.

#[path = "Row/Base.rs"]
pub mod Base;

#[path = "Row/VSCodeAPI.rs"]
pub mod VSCodeAPI;
