//! # ValidateModel::Parse::Rust::Handler::Handler_Visitor: leaf

pub(in crate::Parse) struct Struct {
	pub(in crate::Parse) Entries: Vec<Generate_Entry>,

	pub(in crate::Parse) Found: bool,
}

pub mod ImplVisit;

use crate::Parse::Rust::Handler::Generate_Entry::Struct as Generate_Entry;
