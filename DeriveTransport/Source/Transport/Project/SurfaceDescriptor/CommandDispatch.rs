//! # DeriveTransport::Transport::Project::SurfaceDescriptor::CommandDispatch: command dispatch rows
//!
//! ## Contract
//!
//! - `Rows(StorePath, Tests) ->
//!   Result<Vec<Common::Surface::Descriptor::Struct>, String>`: reads the Rest
//!   contribution command dispatch rows from the shared knowledge store
//!   (`Store::Derived::Kind::ContributionRegistry`, keys `Command/*`) and
//!   projects one canonical `Contribution:Command.<ID>` SurfaceDescriptor row
//!   per unique command id.
//! - Each row carries the typed dispatch contract in the existing surface
//!   policy slots: `Provider` is the dispatch class (`Native`, `Relay`,
//!   `ForwardRenderer`, `AwaitedRenderer`, `ExtHostProxy`, `Disabled`,
//!   `Discard`); `ReplyPolicy` is the reply shape (`Reply`/`None`); `Owner` is
//!   the closed owning plane mapped from the dispatch owner (`StockRenderer`,
//!   `Mountain`, `ExtHost` -> `Node`, `Disabled` -> `None`); `Guard` is
//!   `OwnerGate:<dispatch owner>` and, for a typed reason, appends
//!   `;Reason:<reason>`; `Match` is `Source:<source>;Side:<merged side>`;
//!   `Tile` is `Command`; `Source` is `Store::Derived::ContributionRegistry`;
//!   `Disabled` rows are Implementation `Disabled`, State `Owned`, Verification
//!   `None`.
//! - `MUST` refuse incomplete or stale dispatch facts: missing rows, duplicate
//!   ids, unknown Source/Owner/Dispatch/Reply/Side values, inconsistent
//!   reply/dispatch or disabled owner/reason pairs, a `Native`/`Relay` row with
//!   no handler-key binding to a typed route row (or `Relay` for a
//!   workbench-internal relay row), a catalog command id or typed route command
//!   without a dispatch row, and rows with an empty or inconsistent source
//!   digest.
//! - `MUST` derive only from the typed dispatch rows and typed route rows; no
//!   command id lists or prefixes exist here.
//!
//! ## Limits
//!
//! - Derivation validation only: it does not regenerate the store, the Rest
//!   contribution artifacts or the generated SurfaceDescriptor projections.
//! - Handler-key binding compares the dispatch row against the typed route row;
//!   the authored Mountain host-action table is checked by the Mountain
//!   registration gate test (`routed_handler_keys_bind_authored_host_actions`).

/// One command dispatch row read from the Rest contribution projection.
struct Dispatch_Row {
	ID: String,

	Side: String,

	Source: String,

	Owner: String,

	Dispatch: String,

	Reply: String,

	Reason: String,

	Handler_Key: String,

	Routed: bool,
}

/// Read the typed dispatch rows, validate completeness, binding and freshness,
/// and build one canonical SurfaceDescriptor row per unique command id.
pub fn Rows(
	Store_Path: &Path,

	Tests: &str,
) -> Result<Vec<Descriptor::Struct>, String> {
	let Derived = Store::Derived::Read::Fn(
		Store_Path,
		Store::Derived::Kind::DerivedKindEnum::ContributionRegistry,
	)
	.map_err(|Why| {
		format!(
			"surface-descriptor: contribution command dispatch rows: {Why}; \
			 run Rest Inspect Fact"
		)
	})?;

	let mut Dispatch_Map: BBTreeMap<String, Dispatch_Row> = BBTreeMap::new();

	let mut Source_Digest: Option<String> = None;

	for Row in &Derived {
		if !Row.Key.starts_with("Command/") {
			continue;
		}

		let ID = super::Cell::TextValue::Fn(Row, "ID");

		if ID.is_empty() {
			return Err(format!(
				"surface-descriptor: dispatch row `{}` has an empty ID",
				Row.Key
			));
		}

		if Dispatch_Map.contains_key(&ID) {
			return Err(format!(
				"surface-descriptor: duplicate command dispatch row `{ID}`"
			));
		}

		if Row.Source_Digest.is_empty() {
			return Err(format!(
				"surface-descriptor: command dispatch row `{ID}` has no source \
				 digest; run Rest Inspect Fact"
			));
		}

		match &Source_Digest {
			None => Source_Digest = Some(Row.Source_Digest.clone()),

			Some(Existing) if Existing != &Row.Source_Digest => {
				return Err(String::from(
					"surface-descriptor: command dispatch rows carry mixed source \
					 digests; run Rest Inspect Fact",
				));
			},

			Some(_) => {},
		}

		let Entry = Dispatch_Row {
			ID: ID.clone(),

			Side: super::Cell::TextValue::Fn(Row, "Side"),

			Source: super::Cell::TextValue::Fn(Row, "Source"),

			Owner: super::Cell::TextValue::Fn(Row, "Owner"),

			Dispatch: super::Cell::TextValue::Fn(Row, "Dispatch"),

			Reply: super::Cell::TextValue::Fn(Row, "Reply"),

			Reason: super::Cell::TextValue::Fn(Row, "Reason"),

			Handler_Key: super::Cell::TextValue::Fn(Row, "Handler_Key"),

			Routed: super::Cell::Flag::Fn(Row, "Routed"),
		};

		Validate_Values(&Entry)?;

		Dispatch_Map.insert(ID, Entry);
	}

	if Dispatch_Map.is_empty() {
		return Err(String::from(
			"surface-descriptor: no contribution command dispatch rows in the \
			 knowledge store; run Rest Inspect Fact",
		));
	}

	let Route_Rows =
		Store::Contract::Route::Read(Store_Path).map_err(|Why| {
			format!(
				"surface-descriptor: route rows for dispatch binding: {Why}"
			)
		})?;

	let mut Routes: BBTreeMap<String, (String, String)> = BBTreeMap::new();

	for Each in &Route_Rows {
		if !Each.Command.is_empty() {
			Routes.insert(
				Each.Command.clone(),
				(Each.Handler.clone(), Each.Capability.clone()),
			);
		}
	}

	for Entry in Dispatch_Map.values() {
		Bind_Handler(Entry, &Routes)?;
	}

	let Command_Rows =
		Store::Contract::Command::Read(Store_Path).map_err(|Why| {
			format!("surface-descriptor: catalog command rows: {Why}")
		})?;

	let mut Catalog_IDs: BBTreeSet<String> = BBTreeSet::new();

	for Each in &Command_Rows {
		if !Each.ID.is_empty() {
			Catalog_IDs.insert(Each.ID.clone());
		}
	}

	for ID in &Catalog_IDs {
		if !Dispatch_Map.contains_key(ID) {
			return Err(format!(
				"surface-descriptor: catalog command `{ID}` has no dispatch row"
			));
		}
	}

	for Command in Routes.keys() {
		if !Dispatch_Map.contains_key(Command) {
			return Err(format!(
				"surface-descriptor: route command `{Command}` has no dispatch row"
			));
		}
	}

	let mut Out: Vec<Descriptor::Struct> =
		Vec::with_capacity(Dispatch_Map.len());

	for Entry in Dispatch_Map.values() {
		Out.push(Descriptor_Row(Entry, Tests));
	}

	Ok(Out)
}

/// Validates the closed typed values and the dispatch/reply/owner/reason rules
/// of one dispatch row.
fn Validate_Values(Entry: &Dispatch_Row) -> Result<(), String> {
	const Sources: &[&str] =
		&["Route", "Extension", "ExtHostAPI", "Workbench", "Reference"];

	const Owners: &[&str] =
		&["StockRenderer", "Mountain", "ExtHost", "Disabled"];

	const Dispatches: &[&str] = &[
		"Native",
		"Relay",
		"ForwardRenderer",
		"AwaitedRenderer",
		"ExtHostProxy",
		"Disabled",
		"Discard",
	];

	const Replies: &[&str] = &["Reply", "None"];

	const Sides: &[&str] = &["browser", "node", "both", "unknown"];

	if !Sources.contains(&Entry.Source.as_str()) {
		return Err(format!(
			"surface-descriptor: command `{}` has unknown dispatch source `{}`",
			Entry.ID, Entry.Source
		));
	}

	if !Owners.contains(&Entry.Owner.as_str()) {
		return Err(format!(
			"surface-descriptor: command `{}` has unknown dispatch owner `{}`",
			Entry.ID, Entry.Owner
		));
	}

	if !Dispatches.contains(&Entry.Dispatch.as_str()) {
		return Err(format!(
			"surface-descriptor: command `{}` has unknown dispatch class `{}`",
			Entry.ID, Entry.Dispatch
		));
	}

	if !Replies.contains(&Entry.Reply.as_str()) {
		return Err(format!(
			"surface-descriptor: command `{}` has unknown reply shape `{}`",
			Entry.ID, Entry.Reply
		));
	}

	if !Sides.contains(&Entry.Side.as_str()) {
		return Err(format!(
			"surface-descriptor: command `{}` has unknown merged side `{}`",
			Entry.ID, Entry.Side
		));
	}

	let Reply_Expected = matches!(
		Entry.Dispatch.as_str(),
		"Native" | "Relay" | "AwaitedRenderer" | "ExtHostProxy"
	);

	if (Entry.Reply == "Reply") != Reply_Expected {
		return Err(format!(
			"surface-descriptor: command `{}` dispatch `{}` with reply `{}`",
			Entry.ID, Entry.Dispatch, Entry.Reply
		));
	}

	if Entry.Dispatch == "Disabled" {
		if Entry.Owner != "Disabled" || Entry.Reason.is_empty() {
			return Err(format!(
				"surface-descriptor: disabled command `{}` needs owner Disabled \
				 and a typed reason",
				Entry.ID
			));
		}
	} else if Entry.Owner == "Disabled" {
		return Err(format!(
			"surface-descriptor: command `{}` has owner Disabled without \
			 dispatch Disabled",
			Entry.ID
		));
	}

	if Entry.Dispatch == "Discard" && Entry.Reason.is_empty() {
		return Err(format!(
			"surface-descriptor: discard command `{}` needs a typed reason",
			Entry.ID
		));
	}

	if Entry.Routed
		&& !matches!(Entry.Dispatch.as_str(), "Native" | "Relay" | "Disabled")
	{
		return Err(format!(
			"surface-descriptor: routed command `{}` has dispatch `{}`",
			Entry.ID, Entry.Dispatch
		));
	}

	Ok(())
}

/// Binds a `Native` or `Relay` dispatch row to the typed route row (or to the
/// workbench-internal `Relay` handler key); a missing or disagreeing binding is
/// refused.
fn Bind_Handler(
	Entry: &Dispatch_Row,

	Routes: &BBTreeMap<String, (String, String)>,
) -> Result<(), String> {
	if Entry.Dispatch == "Native" {
		if !Entry.Routed {
			return Err(format!(
				"surface-descriptor: native command `{}` is not route-backed",
				Entry.ID
			));
		}

		if Entry.Handler_Key.is_empty() {
			return Err(format!(
				"surface-descriptor: native command `{}` has no handler key",
				Entry.ID
			));
		}

		let Some((Handler, _)) = Routes.get(&Entry.ID) else {
			return Err(format!(
				"surface-descriptor: native command `{}` has no route row binding \
				 handler `{}`",
				Entry.ID, Entry.Handler_Key
			));
		};

		if Handler != &Entry.Handler_Key {
			return Err(format!(
				"surface-descriptor: native command `{}` handler key `{}` \
				 disagrees with route handler `{Handler}`",
				Entry.ID, Entry.Handler_Key
			));
		}
	} else if Entry.Dispatch == "Relay" {
		if Entry.Handler_Key.is_empty() {
			return Err(format!(
				"surface-descriptor: relay command `{}` has no handler key",
				Entry.ID
			));
		}

		if Entry.Routed {
			let Some((Handler, Capability)) = Routes.get(&Entry.ID) else {
				return Err(format!(
					"surface-descriptor: relay route `{}` has no route row",
					Entry.ID
				));
			};

			if Handler != &Entry.Handler_Key {
				return Err(format!(
					"surface-descriptor: relay route `{}` handler key `{}` \
					 disagrees with route handler `{Handler}`",
					Entry.ID, Entry.Handler_Key
				));
			}

			if Capability.as_str() != "CommandRelay" {
				return Err(format!(
					"surface-descriptor: relay route `{}` lacks the CommandRelay \
					 capability",
					Entry.ID
				));
			}
		} else if Entry.Handler_Key != "Relay" {
			return Err(format!(
				"surface-descriptor: workbench-internal relay command `{}` must \
				 use the Relay handler key",
				Entry.ID
			));
		}
	}

	Ok(())
}

/// Builds the canonical `Contribution:Command.<ID>` SurfaceDescriptor row from
/// one validated dispatch row.
fn Descriptor_Row(Entry: &Dispatch_Row, Tests: &str) -> Descriptor::Struct {
	let mut Out = super::Row::Base::Fn(
		Kind::Enum::Contribution,
		Pattern::Enum::Command,
		"Command",
		&Entry.ID,
		"Store::Derived::ContributionRegistry",
	);

	Out.TypeSignature = format!("Command<{}>", Entry.ID);

	Out.Direction = "ClientToHost".to_string();

	Out.Codec = "Hosted::Boundary".to_string();

	Out.Owner = Owner_Plane(&Entry.Owner).to_string();

	Out.ReplyPolicy = Entry.Reply.clone();

	Out.Guard = Guard_Label(Entry);

	Out.SessionScope = "Window".to_string();

	Out.Capability = "TierCommand".to_string();

	Out.Tier = match Entry.Owner.as_str() {
		"Mountain" => "Mountain",

		"ExtHost" => "Node",

		_ => "Stock",
	}
	.to_string();

	Out.Family = "Command".to_string();

	Out.Source = "Store::Derived::ContributionRegistry".to_string();

	Out.Tests = Tests.to_string();

	Out.Tile = "Command".to_string();

	Out.Match = format!("Source:{};Side:{}", Entry.Source, Entry.Side);

	Out.Provider = Entry.Dispatch.clone();

	Out.RowState = "Descriptor".to_string();

	if Entry.Dispatch == "Disabled" {
		Out.State = State::Lifecycle::Enum::Owned;

		Out.Implementation = State::Implementation::Enum::Disabled;

		Out.Verification = State::Verification::Enum::None;
	} else {
		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = match Entry.Owner.as_str() {
			"Mountain" => State::Implementation::Enum::Native,

			"ExtHost" => State::Implementation::Enum::Bridge,

			_ => State::Implementation::Enum::Stock,
		};

		Out.Verification = State::Verification::Enum::Static;
	}

	Out.Weight = 1;

	Out
}

/// Maps the dispatch owner to the closed Surface owning plane.
fn Owner_Plane(Owner: &str) -> &'static str {
	match Owner {
		"StockRenderer" => "StockRenderer",

		"Mountain" => "Mountain",

		"ExtHost" => "Node",

		_ => "None",
	}
}

/// Builds the parameterized owner-gate label carrying the exact dispatch owner
/// and, when present, the typed disable/discard reason.
fn Guard_Label(Entry: &Dispatch_Row) -> String {
	if Entry.Reason.is_empty() {
		format!("OwnerGate:{}", Entry.Owner)
	} else {
		format!("OwnerGate:{};Reason:{}", Entry.Owner, Entry.Reason)
	}
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Common::Surface::{Descriptor, Kind, Pattern, State};
