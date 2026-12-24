//! # Format::Model::Show::Order: The order the per-pass counts print in.
//!
//! ## Contract
//!
//! - `Const`: The order the per-pass counts print in.
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Show`; the parent module owns the shared contract.

use crate::Format::{Kind, Model::Report, Target};

/// The order the per-pass counts print in.
pub const Const:[Kind::Enum; 6] = [
