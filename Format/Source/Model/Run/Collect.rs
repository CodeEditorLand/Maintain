//! # Format::Model::Run::Collect: The paths of one pass, in walk order.
//!
//! ## Contract
//!
//! - `Fn`: The paths of one pass, in walk order.
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Run`; the parent module owns the shared
//!   contract.

/// The paths of one pass, in walk order.
pub fn Fn(Targets:&[Target::Struct], Pass:Kind::FormatKindEnum) -> Vec<PathBuf> {
	let mut Out:Vec<PathBuf> = Vec::new();

	for Each in Targets {
		if Each.Kind == Pass {
			Out.push(Each.Path.clone());
		}
	}

	Out
}

use std::path::{
	Path,
	PathBuf,
};

use crate::{
	Kind,
	Target,
};
