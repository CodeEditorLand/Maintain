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

	Targets.iter().filter(|Each| Each.Kind == Pass).count()
}

use crate::Format::{Kind, Model::Report, Target};
