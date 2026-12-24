//! # Codegen::Output::Transport::Rust::Classified: render one classified row as a Rust const element
//!
//! ## Contract
//!
//! - `Fn(Row:&Project::Classified) -> String`: render one classified row as a
//!   Rust const element line.

/// Render one classified row as a Rust const element line.
pub fn Fn(Row:&Project::Classified::Struct) -> String {
	format!(
		"\tClassified {{ Source:{}, ID:{}, Reason:{} }},",
		super::Quote::Fn(&Row.Source),
		super::Quote::Fn(&Row.ID),
		super::Quote::Fn(&Row.Reason)
	)
}

use crate::Derive::Transport::Project;
