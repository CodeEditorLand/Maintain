//! # FeatureMatrix::Facts: VS Code knowledge counts from the Rest fact tables
//!
//! ## Contract
//!
//! - `Knowledge`: row counts for every table in `Contract::FactTables` and the
//!   `Side` distribution of the sided tables (`services`, `channels`,
//!   `commands`).
//! - `Read(Root)`: reads every scanned fact table, the `vscode-api` side pass
//!   and the optional `packages` table as typed rows from
//!   `Target/Knowledge.redb` through the `Store` family `JSON_Rows` helper.
//!
//! ## Limits
//!
//! - Counts only; row-level identities stay owned by the Rest fact tables and
//!   `KnowledgeDCE`/`ServiceGraph`.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

/// The VS Code knowledge counts the matrix publishes.
#[derive(Clone, Debug, Default)]
pub struct Knowledge {

	pub Counts: BBTreeMap<String, usize>,

	pub ServicesBySide: BBTreeMap<String, usize>,

	pub ChannelsBySide: BBTreeMap<String, usize>,

	pub CommandsBySide: BBTreeMap<String, usize>,
}

impl Knowledge {

	/// Number of rows in a fact table (`0` when absent).
	pub fn Count(&self, Table: &str) -> usize {
		*self.Counts.get(Table).unwrap_or(&0)
	}

	/// Rows of one sided table reachable from `Sides` (`both` and `unknown`
	/// rows are always in scope).
	pub fn Slice(&self, Table: &str, Sides: &[&str]) -> usize {
		let By_Side = match Table {
			"services" => &self.ServicesBySide,

			"channels" => &self.ChannelsBySide,

			"commands" => &self.CommandsBySide,

			_ => return 0,
		};

		By_Side
			.iter()
			.filter(|(Side, _)| {
				matches!(Side.as_str(), "both" | "unknown")

					|| Sides.iter().any(|Each| *Each == Side.as_str())
			})
			.map(|(_, Count)| *Count)
			.sum()
	}
}

/// Validates the knowledge counts: each sided table's side distribution sums to
/// its row count.
pub fn Validate_Knowledge(Body: &Knowledge) -> Result<(), String> {

	for (Table, By_Side) in [
		("services", &Body.ServicesBySide),

		("channels", &Body.ChannelsBySide),

		("commands", &Body.CommandsBySide),
	] {
		let Distributed: usize = By_Side.values().copied().sum();

		if Distributed != Body.Count(Table) {
			return Err(format!(
				"feature-matrix knowledge: {Table} side distribution {Distributed} != rows {}",

				Body.Count(Table)
			));
		}
	}

	Ok(())
}

// Canonical feature-matrix knowledge Container kind (`Body = Knowledge`).
Common::Define_Notice_Kind!(
	KnowledgeKind,

	"FeatureMatrixKnowledge",

	Knowledge,

	Columns = ["Counts", "ServicesBySide", "ChannelsBySide", "CommandsBySide"],

	Validate = Validate_Knowledge
);

/// Canonical Container row for the VS Code knowledge counts.
pub type KnowledgeContainer = Common::Notice::Row<KnowledgeKind>;

impl Knowledge {

	/// Total fact rows across every scanned table, measured in Containers (1
	/// row = 1 C).
	pub fn Total(&self) -> Common::Notice::ContainerCount {
		Common::Notice::ContainerCount::New(
			self.Counts.values().copied().sum::<usize>() as u64,
		)
	}

	/// Wraps these knowledge counts as one canonical Container row.
	pub fn As_Container(&self) -> KnowledgeContainer {
		KnowledgeContainer::From_Body(
			String::from("FeatureMatrix:Knowledge"),

			self.clone(),
		)
	}
}

/// The typed store rows for one scanned fact table, when it is store-backed.
fn Store_Rows(
	Store: &Path,

	Table: &str,
) -> Option<Result<Vec<serde_json::Value>, String>> {

	match Table {
		"services" => Some(Store::Contract::Service::JSON_Rows(Store)),

		"channels" => Some(Store::Contract::Channel::JSON_Rows(Store)),

		"commands" => Some(Store::Contract::Command::JSON_Rows(Store)),

		"extensionpoints" => {
			Some(Store::Interface::ExtensionPoint::JSON_Rows(Store))
		},

		"conditions" => Some(Store::Contract::Condition::JSON_Rows(Store)),

		"keybindings" => Some(Store::Inventory::Keybinding::JSON_Rows(Store)),

		"menus" => Some(Store::Inventory::Menu::JSON_Rows(Store)),

		"surfaces" => Some(Store::Inventory::Surface::JSON_Rows(Store)),

		"proxies" => Some(Store::Contract::Proxy::JSON_Rows(Store)),

		"statefamilies" => {
			Some(Store::Lifecycle::StateFamily::JSON_Rows(Store))
		},

		"mined" => Some(Store::Knowledge::Mined::JSON_Rows(Store)),

		"vscode-api" => Some(Store::Upstream::VSCodeAPI::JSON_Rows(Store)),

		"packages" => Some(Store::Upstream::PackageReach::JSON_Rows(Store)),

		_ => None,
	}
}

/// Read every fact table's row count and the sided distributions.
///
/// # Errors
///
/// Returns a message naming the fact table when its store rows cannot be read
/// or the table is not store-backed.
pub fn Read(Root: &Path) -> Result<Knowledge, String> {

	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let mut Knowledge = Knowledge::default();

	for Table in super::Contract::FactTables
		.iter()
		.chain(super::Contract::OptionalFactTables.iter())
		.copied()

	{
		let Some(Result) = Store_Rows(&Store, Table) else {
			return Err(format!("{Table}: unknown fact table"));
		};

		let Rows: Vec<serde_json::Value> = Result.map_err(|Cause| {
			format!("{Table} in {}: {Cause}", Store.display())
		})?;

		Knowledge.Counts.insert(Table.to_string(), Rows.len());

		if !super::Contract::SidedTables.contains(&Table) {
			continue;
		}

		let mut By_Side: BBTreeMap<String, usize> = BBTreeMap::new();

		for Row in &Rows {
			*By_Side
				.entry(
					Hosted::JSON::Field::Str::Fn(Row, "Side")
						.unwrap_or("unknown")
						.to_string(),
				)
				.or_insert(0) += 1;
		}

		match Table {
			"services" => Knowledge.ServicesBySide = By_Side,

			"channels" => Knowledge.ChannelsBySide = By_Side,

			"commands" => Knowledge.CommandsBySide = By_Side,

			_ => {},
		}
	}

	Ok(Knowledge)
}
