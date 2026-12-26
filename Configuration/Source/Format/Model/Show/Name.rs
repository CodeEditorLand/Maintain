//! # Format::Model::Show::Name: The word a line prints for one pass: the word `--Only` accepts.
//!
//! ## Contract
//!
//! - `Fn`: The word a line prints for one pass: the word `--Only` accepts.
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Show`; the parent module owns the shared
//!   contract.

/// The word a line prints for one pass: the word `--Only` accepts.
pub fn Fn(Pass:&Kind::Enum) -> String {

	match Pass.to_possible_value() {
		Some(Each) => Each.get_name().to_string(),

		None => String::new(),
	}
}

use clap::ValueEnum;

use crate::Format::{Kind, Model::Report, Target};
