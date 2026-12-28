//! # Format::Model::Show::Tally: How many targets one pass has.
//!
//! ## Contract
//!
//! - `Fn`: How many targets one pass has.
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Show`; the parent module owns the shared
//!   contract.

/// How many targets one pass has.
pub fn Fn(Targets:&[Target::Struct], Pass:Kind::Enum) -> usize {

	M!(Counted(Targets, |Each| Each.Kind == Pass))
}

use crate::Format::{Kind, Model::Report, Target};
