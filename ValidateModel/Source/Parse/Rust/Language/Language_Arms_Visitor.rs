//! # ValidateModel::Parse::Rust::Language::Language_Arms_Visitor: leaf

pub(in crate::Parse) struct Struct {
	pub(in crate::Parse) Arms: Vec<String>,

	pub(in crate::Parse) Seen: BBTreeSet<String>,
}

pub mod ImplVisit;

use bbtree::unsync::{BBTreeSet};
