//! # ValidateModel::Parse::TypeScript::Tier::Tier_Defaults_Visitor: leaf

pub(in crate::Parse) struct Struct {
	pub(in crate::Parse) Defaults: BBTreeMap<String, Tier_Pick>,
}

pub mod ImplVisit;

use bbtree::unsync::{BBTreeMap};

use crate::Parse::TypeScript::Tier::Tier_Pick::Struct as Tier_Pick;
