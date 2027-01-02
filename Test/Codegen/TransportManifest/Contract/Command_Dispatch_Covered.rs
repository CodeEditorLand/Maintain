//! # Test::Codegen::TransportManifest::Contract::Command_Dispatch_Covered: every command dispatch row has one Command SurfaceDescriptor row carrying the typed dispatch contract

/// Every unique command dispatch row in the Rest contribution projection has
/// exactly one `Command` SurfaceDescriptor row carrying Source/Owner/Dispatch/
/// Reply/Reason and the merged Side in the existing policy slots; no catalog
/// command is missing; disabled rows stay typed-disabled with a reason; counts
/// come from the rows, not literals.
#[test]
fn Command_Dispatch_Covered() {
	let Model = crate::Support::Model::Fn();

	let Root = crate::Support::Root::Fn();

	let Rows =
		::DeriveTransport::Transport::Project::SurfaceDescriptor::Derive::Fn(
			&Model, &Root,
		)
		.expect("surface descriptors derive");

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Derived = ::Store::Derived::Read::Fn(
		&Store_Path,
		::Store::Derived::Kind::DerivedKindEnum::ContributionRegistry,
	)
	.expect("derived contribution registry rows");

	let mut Expected: BBTreeMap<
		String,
		(String, String, String, String, String, String),
	> = BBTreeMap::new();

	for Row in &Derived {
		if !Row.Key.starts_with("Command/") {
			continue;
		}

		let ID = Cell(Row, "ID");

		if ID.is_empty() {
			continue;
		}

		let Fields = (
			Cell(Row, "Side"),
			Cell(Row, "Source"),
			Cell(Row, "Owner"),
			Cell(Row, "Dispatch"),
			Cell(Row, "Reply"),
			Cell(Row, "Reason"),
		);

		assert!(
			Expected.insert(ID.clone(), Fields).is_none(),
			"unique dispatch row for {ID}"
		);
	}

	assert!(
		!Expected.is_empty(),
		"command dispatch rows are present in the knowledge store"
	);

	let Command_Rows: Vec<&Common::Notice::SurfaceDescriptor> =
		Rows.iter().filter(|Row| Row.Body.Family == "Command").collect();

	assert_eq!(
		Command_Rows.len(),
		Expected.len(),
		"one Command SurfaceDescriptor row per unique command dispatch row"
	);

	let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

	for Row in &Command_Rows {
		let Body = &Row.Body;

		assert!(
			Seen.insert(Body.Member.as_str()),
			"duplicate command descriptor row {}",
			Body.Member
		);

		let Fields = Expected.get(&Body.Member).unwrap_or_else(|| {
			panic!("command {} has no dispatch row", Body.Member)
		});

		let (Side, Source, Owner, Dispatch, Reply, Reason) = Fields;

		assert_eq!(Body.Provider, *Dispatch, "{} dispatch class", Body.Member);

		assert_eq!(Body.ReplyPolicy, *Reply, "{} reply shape", Body.Member);

		assert_eq!(
			Body.Match,
			format!("Source:{Source};Side:{Side}"),
			"{} dispatch source and merged side",
			Body.Member
		);

		assert_eq!(
			Body.Owner,
			Owner_Plane(Owner),
			"{} owning plane",
			Body.Member
		);

		let mut Guard = format!("OwnerGate:{Owner}");

		if !Reason.is_empty() {
			Guard.push_str(&format!(";Reason:{Reason}"));
		}

		assert_eq!(
			Body.Guard, Guard,
			"{} owner gate and typed reason",
			Body.Member
		);

		assert_eq!(Body.Source, "Store::Derived::ContributionRegistry");

		assert_eq!(Body.Tile, "Command");

		assert!(
			matches!(
				Dispatch.as_str(),
				"Native"
					| "Relay"
					| "ForwardRenderer"
					| "AwaitedRenderer"
					| "ExtHostProxy"
					| "Disabled"
					| "Discard"
			),
			"{} dispatch class is closed",
			Body.Member
		);

		if Dispatch == "Disabled" {
			assert_eq!(
				Body.Implementation,
				Common::Surface::State::Implementation::Enum::Disabled,
				"{} disabled implementation",
				Body.Member
			);

			assert_eq!(
				Body.State,
				Common::Surface::State::Lifecycle::Enum::Owned,
				"{} disabled state",
				Body.Member
			);

			assert_eq!(
				Body.Verification,
				Common::Surface::State::Verification::Enum::None,
				"{} disabled verification",
				Body.Member
			);

			assert!(!Reason.is_empty(), "{} disabled reason", Body.Member);
		} else {
			assert_ne!(
				Body.Implementation,
				Common::Surface::State::Implementation::Enum::Disabled,
				"{} is not disabled",
				Body.Member
			);
		}
	}

	let Catalog = ::Store::Contract::Command::Read(&Store_Path)
		.expect("catalog command rows");

	for Each in &Catalog {
		if Each.ID.is_empty() {
			continue;
		}

		assert!(
			Expected.contains_key(&Each.ID),
			"catalog command {} has no dispatch row",
			Each.ID
		);

		assert!(
			Command_Rows.iter().any(|Row| Row.Body.Member == Each.ID),
			"catalog command {} has no Command descriptor row",
			Each.ID
		);
	}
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

/// Reads one text cell of a derived row, or the empty string.
fn Cell(Row: &::Store::Derived::Row::DerivedRowType, Name: &str) -> String {
	Row.Values
		.iter()
		.find(|Each| Each.Name == Name)
		.and_then(|Each| {
			match &Each.Value {
				::Store::Derived::Value::DerivedValueEnum::Text(Text) => {
					Some(Text.clone())
				},

				_ => None,
			}
		})
		.unwrap_or_default()
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
