//! # DeriveTransport::Transport::Project::EnvironmentIdentity: environment identity rows
//!
//! ## Contract
//!
//! - Projects environment identity rows for the transport manifest.
//!
//! ## Limits
//!
//! - Derived only from upstream facts; no hand-maintained table.

use Common::Surface::{Kind, Pattern, State};

/// EnvironmentIdentity row body.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct EnvironmentIdentityRow {
	pub EnvironmentID: String,
	pub IdentityType: String,
}

/// EnvironmentIdentity Container subject kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EnvironmentIdentityKind;

impl Common::Notice::Kind for EnvironmentIdentityKind {
	type Body = EnvironmentIdentityRow;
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
	const Name:&'static str = "EnvironmentIdentity";
}

/// One EnvironmentIdentity Container row.
pub type Row = Common::Notice::Container<EnvironmentIdentityKind>;

/// Projects the EnvironmentIdentity rows from upstream facts.
pub fn Rows(_LandRoot: &std::path::Path) -> Vec<Row> {
	// TODO: Implement from upstream facts
	Vec::new()
}