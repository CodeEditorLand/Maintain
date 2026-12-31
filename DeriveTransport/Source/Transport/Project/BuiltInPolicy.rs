//! # DeriveTransport::Transport::Project::BuiltInPolicy: built-in extension shipping policy rows
//!
//! ## Contract
//!
//! - Projects one row per upstream built-in extension and one per upstream
//!   product.json builtInExtensions pin from Store::Upstream::ContributionExtension.
//! - The typed Rest::Exclude::BuiltIn shipping decision and upstream product.json
//!   fields (proposals grant policy, builtInExtensionsEnabledWithAutoUpdates,
//!   package-closure fields) are carried.
//!
//! ## Limits
//!
//! - Derived only from upstream facts; no hand-maintained table.

use Common::Surface::{Kind, Pattern, State};

/// Built-in policy row body.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct BuiltInPolicyRow {
	pub ExtensionID: String,
	pub ShippingDecision: String,
	pub ProposalsGrantPolicy: bool,
	pub AutoUpdatesEnabled: bool,
}

/// BuiltInPolicy Container subject kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BuiltInPolicyKind;

impl Common::Notice::Kind for BuiltInPolicyKind {
	type Body = BuiltInPolicyRow;
	type Status = Common::Notice::NoticeStatus::Enum;
	type Authority = String;
	type Rule = Common::Notice::RuleFields;
	type Origin = Common::Notice::OriginFields;
	type Measure = Common::Notice::ContainerMeasure;
	type Context = Common::Notice::ContextFields;
	type Link = Common::Notice::LinkFields;
	type Ability = Common::Notice::AbilityFields;
	type View = Common::Notice::ViewFields;
	type Store = Common::Notice::StoreFields;
	type Layout = Common::Notice::LayoutFields;
	type Wire = Common::Notice::WireFields;
	type Shape = Common::Notice::ShapeFields;
	type Channel = Common::Notice::Channel;
	type Facets = Common::Notice::NoFacets;
	const Name:&'static str = "BuiltInPolicy";
}

/// One BuiltInPolicy Container row.
pub type Row = Common::Notice::Container<BuiltInPolicyKind>;

/// Projects the BuiltInPolicy rows from upstream facts.
pub fn Rows(_LandRoot: &std::path::Path) -> Vec<Row> {
	// TODO: Implement from upstream facts
	Vec::new()
}