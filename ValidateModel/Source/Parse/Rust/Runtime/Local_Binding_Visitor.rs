//! # ValidateModel::Parse::Rust::Runtime::Local_Binding_Visitor: leaf

pub(in crate::Parse) struct Struct {
	pub(in crate::Parse) Names: BBTreeSet<String>,

	pub(in crate::Parse) Values: BBTreeSet<String>,
}

pub mod ImplVisit;

use bbtree::unsync::{BBTreeSet};
