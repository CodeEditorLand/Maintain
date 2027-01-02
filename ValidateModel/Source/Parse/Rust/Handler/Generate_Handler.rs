//! # ValidateModel::Parse::Rust::Handler::Generate_Handler: leaf

/// The command list and the 1-based line where the handler block starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Commands in declaration order.
	pub Entries: Vec<Generate_Entry>,

	/// 1-based line of the `generate_handler` macro.
	pub Start_Line: usize,
}

use crate::Parse::Rust::Handler::Generate_Entry::Struct as Generate_Entry;
