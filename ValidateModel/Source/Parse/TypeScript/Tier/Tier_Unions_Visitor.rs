//! # ValidateModel::Parse::TypeScript::Tier::Tier_Unions_Visitor: leaf

pub(in crate::Parse) struct Struct {
	pub(in crate::Parse) Unions: BBTreeMap<String, BBTreeSet<String>>,
}

pub mod ImplVisit;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
