//! # DeriveTransport::Transport::Project::Classified: One source row that is not a manifest row.
//!
//! ## Contract
//!
//! - Struct: typed body row of one classified source row (source table, source
//!   id, reason).
//! - ClassifiedKind: Container subject kind; Row =
//!   Common::Notice::Container<ClassifiedKind> is the canonical classified row
//!   (NoticeID = source row ID, Body = Struct).
//! - SourceKind/Source: typed Source Container row; Row::Source_Link projects
//!   the typed StoredIn Link from the classified row to its Source Container
//!   (no string identity parsing such as <Source>:<ID>; resolution/acyclicity
//!   laws apply to the Link).
//! - New(Source, ID, Reason) builds one canonical classified Container row;
//!   Sources(Rows) projects the distinct Source Container rows referenced by
//!   classified rows.
//!
//! ## Limits
//!
//! - One leaf of DeriveTransport::Transport::Project; the parent module owns
//!   the shared contract.

/// One source row that is not a manifest row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ProjectClassified {
	/// The source table that owns the row.
	pub Source: String,

	/// The source row identifier.
	pub ID: String,

	/// Why the row is not a manifest row.
	pub Reason: String,
}

/// Classified source row Container subject kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ClassifiedKind;

impl Common::Notice::Kind for ClassifiedKind {
	type Body = ProjectClassified;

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

	const Name: &'static str = "Classified";
}

/// One classified source row: canonical Container row.
pub type Row = Common::Notice::Container<ClassifiedKind>;

/// Typed body row of one classified Source Container.
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct SourceFields {
	/// Source table name (EffectClaim, Protocol, CommonRoute, ChannelServer,
	/// RestChannel, Proxy, Surface, Command, MainThreadProtocol).
	pub Name: String,
}

/// Classified Source Container subject kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SourceKind;

impl Common::Notice::Kind for SourceKind {
	type Body = SourceFields;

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

	const Name: &'static str = "ClassifiedSource";
}

/// One classified Source Container row: Container<SourceKind> with identity
/// Source/<Name>.
pub type Source = Common::Notice::Container<SourceKind>;

/// Builds one classified Source Container row.
pub fn Source_Of(Name: &str) -> Source {
	Source::From_Body(
		format!("Source/{Name}"),
		SourceFields { Name: Name.to_string() },
	)
}

/// Typed StoredIn Link from this classified row to its Source Container.
pub fn Source_Link(
	Row: &Row,
) -> Common::Notice::Link<Common::Notice::StoredIn> {
	Common::Notice::Link::<Common::Notice::StoredIn>::New(
		Row.NoticeID.clone(),
		format!("Source/{}", Row.Body.Source),
		Row.Body.Source.clone(),
	)
}

/// Builds one classified Container row with NoticeID = the source row ID.
pub fn New(Source: String, ID: String, Reason: String) -> Row {
	Row::From_Body(ID.clone(), ProjectClassified { Source, ID, Reason })
}

/// Projects the distinct Source Container rows referenced by classified rows.
pub fn Sources(Rows: &[Row]) -> Vec<Source> {
	let mut Names: Vec<String> = Vec::new();

	for Row in Rows {
		if !Names.iter().any(|Each| Each == &Row.Body.Source) {
			Names.push(Row.Body.Source.clone());
		}
	}

	Names.sort();

	Names.iter().map(|Each| Source_Of(Each)).collect()
}
