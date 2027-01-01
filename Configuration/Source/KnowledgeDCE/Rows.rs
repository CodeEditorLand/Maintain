//! # KnowledgeDCE::Rows: typed derived rows for the DCE plan and state
//!
//! ## Contract
//!
//! - `Plan_Rows(&Plan, PlanDigest)` flattens the derived plan tree into flat
//!   `Derived::KnowledgeDCEPlan` rows: one row per container and one row per
//!   scalar leaf, keyed by its JSON-pointer path (`$`, `$/Summary/Profiles`,
//!   `$/Profiles/<name>/Tiers/<capability>`). Columns are `Section`, `Kind` and
//!   one typed value column (`Text`, `Number` or `Flag`); no JSON text blob is
//!   stored.
//! - `State_Rows(&State, PlanDigest)` projects the state (`Version`, `Stages`,
//!   `PlanDigest`, `CertificateDigest`, `Services`) into
//!   `Derived::KnowledgeDCEState` rows the same way.
//! - `Publish_Derived` replaces both kinds in `Target/Knowledge.redb` through
//!   `Store::Derived::Publish::Fn`; `Publish(Root)` derives read-only and
//!   publishes.
//! - `Read_Plan` / `Read_State` rebuild the typed `serde_json::Value` from the
//!   stored rows (containers, arrays in index order, object keys unescaped); an
//!   absent store or absent kind yields `None`.
//! - `Open_Snapshot` opens one verified `Store::Derived::Read::Snapshot` for
//!   operations that read both the plan and state kinds; `Read_Kind_From` reads
//!   one kind from that snapshot with the same rows and errors as `Read_Kind`.
//! - `Value_From_Rows` is pure and shared by both readers and by the parity
//!   checks.
//!
//! ## Limits
//!
//! - Object keys are escaped with JSON Pointer (`~0` for `~`, `~1` for `/`);
//!   array items are keyed by a zero-padded index so redb key order is array
//!   order.
//! - The plan stays `serde_json::Value` in memory inside the machine (digest
//!   parity); only the store projection is typed rows.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use serde_json::{Map, Number, Value};

/// The store path below `Root`.
pub fn Store_Path(Root: &Path) -> PathBuf {
	Root.join(Common::Profile::Layout::Build::StoreFile::Const)
}

fn Column(
	Name: &str,

	Value: Store::Derived::Value::DerivedValueEnum,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn { Name: Name.to_string(), Value }
}

fn Text_Column(
	Name: &str,

	Value: &str,
) -> Store::Derived::Column::DerivedColumn {
	Column(
		Name,
		Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()),
	)
}

fn Escape(Segment: &str) -> String {
	Segment.replace('~', "~0").replace('/', "~1")
}

fn Unescape(Segment: &str) -> String {
	Segment.replace("~1", "/").replace("~0", "~")
}

fn Flatten(
	Kind: Store::Derived::Kind::DerivedKindEnum,

	Provenance: &str,

	Source_Digest: &str,

	Section: &str,

	Path: &str,

	Value: &Value,

	Out: &mut Vec<Store::Derived::Row::DerivedRowType>,
) {
	let Row = |Values: Vec<Store::Derived::Column::DerivedColumn>| {
		Store::Derived::Row::DerivedRowType::From_Slots(
			Kind,
			Path.to_string(),
			Values,
			Provenance.to_string(),
			Source_Digest.to_string(),
		)
	};

	let Base =
		|| vec![Text_Column("Section", Section), Text_Column("Path", Path)];

	match Value {
		Value::Object(Map_Value) => {
			let mut Values = Base();

			Values.push(Text_Column("Kind", "Object"));

			Out.push(Row(Values));

			for (Key, Child) in Map_Value {
				Flatten(
					Kind,
					Provenance,
					Source_Digest,
					Section,
					&format!("{Path}/{}", Escape(Key)),
					Child,
					Out,
				);
			}
		},

		Value::Array(Items) => {
			let mut Values = Base();

			Values.push(Text_Column("Kind", "Array"));

			Out.push(Row(Values));

			for (Index, Child) in Items.iter().enumerate() {
				Flatten(
					Kind,
					Provenance,
					Source_Digest,
					Section,
					&format!("{Path}/{Index:08}"),
					Child,
					Out,
				);
			}
		},

		Value::String(Text) => {
			let mut Values = Base();

			Values.push(Text_Column("Kind", "Text"));

			Values.push(Text_Column("Text", Text));

			Out.push(Row(Values));
		},

		Value::Bool(Flag) => {
			let mut Values = Base();

			Values.push(Text_Column("Kind", "Flag"));

			Values.push(Column(
				"Flag",
				Store::Derived::Value::DerivedValueEnum::Flag(*Flag),
			));

			Out.push(Row(Values));
		},

		Value::Number(Number_Value) => {
			let mut Values = Base();

			match Number_Value.as_u64() {
				Some(Unsigned) => {
					Values.push(Text_Column("Kind", "Number"));

					Values.push(Column(
						"Number",
						Store::Derived::Value::DerivedValueEnum::Unsigned(
							Unsigned,
						),
					));
				},

				None => {
					Values.push(Text_Column("Kind", "NumberText"));

					Values.push(Text_Column("Text", &Number_Value.to_string()));
				},
			}

			Out.push(Row(Values));
		},

		Value::Null => {
			let mut Values = Base();

			Values.push(Text_Column("Kind", "Null"));

			Out.push(Row(Values));
		},
	}
}

fn Rows_Of(
	Kind: Store::Derived::Kind::DerivedKindEnum,

	Provenance: &str,

	Source_Digest: &str,

	Root_Value: &Value,
) -> Vec<Store::Derived::Row::DerivedRowType> {
	let mut Out: Vec<Store::Derived::Row::DerivedRowType> = Vec::new();

	Flatten(Kind, Provenance, Source_Digest, "Root", "$", Root_Value, &mut Out);

	Out
}

/// Typed rows of the derived DCE plan.
pub fn Plan_Rows(
	Plan: &Value,

	Plan_Digest: &str,
) -> Vec<Store::Derived::Row::DerivedRowType> {
	Rows_Of(
		Store::Derived::Kind::DerivedKindEnum::KnowledgeDCEPlan,
		"Maintain.KnowledgeDCE@knowledge-dce/5",
		Plan_Digest,
		Plan,
	)
}

/// Typed rows of the derived DCE state.
pub fn State_Rows(
	State: &Value,

	Plan_Digest: &str,
) -> Vec<Store::Derived::Row::DerivedRowType> {
	Rows_Of(
		Store::Derived::Kind::DerivedKindEnum::KnowledgeDCEState,
		"Maintain.KnowledgeDCE@knowledge-dce/5",
		Plan_Digest,
		State,
	)
}

fn Value_Of(Row: &Store::Derived::Row::DerivedRowType) -> Option<Value> {
	let Kind = match Row.Column("Kind") {
		Some(Store::Derived::Value::DerivedValueEnum::Text(Kind)) => {
			Kind.as_str()
		},

		_ => return None,
	};

	match Kind {
		"Text" => {
			match Row.Column("Text") {
				Some(Store::Derived::Value::DerivedValueEnum::Text(Text)) => {
					Some(Value::String(Text.clone()))
				},

				_ => None,
			}
		},

		"Flag" => {
			match Row.Column("Flag") {
				Some(Store::Derived::Value::DerivedValueEnum::Flag(Flag)) => {
					Some(Value::Bool(*Flag))
				},

				_ => None,
			}
		},

		"Number" => {
			match Row.Column("Number") {
				Some(Store::Derived::Value::DerivedValueEnum::Unsigned(
					Number_Value,
				)) => Some(Value::Number(Number::from(*Number_Value))),

				_ => None,
			}
		},

		"NumberText" => {
			match Row.Column("Text") {
				Some(Store::Derived::Value::DerivedValueEnum::Text(Text)) => {
					Text.parse::<i64>()
						.ok()
						.map(|Number_Value| {
							Value::Number(Number::from(Number_Value))
						})
						.or_else(|| {
							Text.parse::<f64>().ok().and_then(|Float| {
								Number::from_f64(Float).map(Value::Number)
							})
						})
				},

				_ => None,
			}
		},

		"Null" => Some(Value::Null),

		_ => None,
	}
}

/// Rebuild one typed `serde_json::Value` from flattened rows.
pub fn Value_From_Rows(
	Rows: &[Store::Derived::Row::DerivedRowType],
) -> Option<Value> {
	enum Node {
		Object(BBTreeMap<String, String>),

		Array(Vec<String>),

		Leaf(Value),
	}

	let mut Nodes: BBTreeMap<String, Node> = BBTreeMap::new();

	for Row in Rows {
		let Kind = match Row.Column("Kind") {
			Some(Store::Derived::Value::DerivedValueEnum::Text(Text)) => {
				Text.as_str()
			},

			_ => return None,
		};

		let Node_Value = match Kind {
			"Object" => Node::Object(BBTreeMap::new()),

			"Array" => Node::Array(Vec::new()),

			_ => Node::Leaf(Value_Of(Row)?),
		};

		Nodes.insert(Row.Key.clone(), Node_Value);
	}

	let mut Children: BBTreeMap<String, Vec<(String, String)>> =
		BBTreeMap::new();

	for Key in Nodes.keys() {
		if Key == "$" {
			continue;
		}

		let (Parent, Segment) = match Key.rsplit_once('/') {
			Some((Parent, Segment)) => {
				(Parent.to_string(), Segment.to_string())
			},

			None => continue,
		};

		Children.entry(Parent).or_default().push((Segment, Key.clone()));
	}

	for List in Children.values_mut() {
		List.sort_by(|Left, Right| Left.0.cmp(&Right.0));
	}

	fn Build(
		Path: &str,

		Nodes: &BBTreeMap<String, Node>,

		Children: &BBTreeMap<String, Vec<(String, String)>>,
	) -> Option<Value> {
		let Children_Of = |At: &str| -> Vec<(String, String)> {
			Children.get(At).cloned().unwrap_or_default()
		};

		match Nodes.get(Path)? {
			Node::Leaf(Value) => Some(Value.clone()),

			Node::Array(_) => {
				let mut Items: Vec<Value> = Vec::new();

				for (_, Child_Path) in Children_Of(Path) {
					Items.push(Build(&Child_Path, Nodes, Children)?);
				}

				Some(Value::Array(Items))
			},

			Node::Object(_) => {
				let mut Map_Value = Map::new();

				for (Segment, Child_Path) in Children_Of(Path) {
					Map_Value.insert(
						Unescape(&Segment),
						Build(&Child_Path, Nodes, Children)?,
					);
				}

				Some(Value::Object(Map_Value))
			},
		}
	}

	Build("$", &Nodes, &Children)
}

/// Read one derived kind from `Target/Knowledge.redb`; `None` when the store
/// or the kind is absent.
pub fn Read_Kind(
	Root: &Path,

	Kind: Store::Derived::Kind::DerivedKindEnum,
) -> Result<Option<Vec<Store::Derived::Row::DerivedRowType>>, String> {
	match Open_Snapshot(Root)? {
		Some(Snapshot) => Read_Kind_From(&Snapshot, Kind),

		None => Ok(None),
	}
}

/// Open one verified derived read snapshot for the plan and state kinds;
/// `None` when the store file is absent.
pub fn Open_Snapshot(
	Root: &Path,
) -> Result<Option<Store::Derived::Read::Snapshot::ReadSnapshotType>, String> {
	let Store_Path = Store_Path(Root);

	if !Store_Path.is_file() {
		return Ok(None);
	}

	Store::Derived::Read::Snapshot::Fn(&Store_Path).map(Some)
}

/// Read one derived kind from an open snapshot; `None` when the kind is empty.
pub fn Read_Kind_From(
	Snapshot: &Store::Derived::Read::Snapshot::ReadSnapshotType,

	Kind: Store::Derived::Kind::DerivedKindEnum,
) -> Result<Option<Vec<Store::Derived::Row::DerivedRowType>>, String> {
	let Rows = Snapshot.Read(Kind)?;

	if Rows.is_empty() {
		return Ok(None);
	}

	Ok(Some(Rows))
}

/// Read the stored plan rows.
pub fn Read_Plan_Rows(
	Root: &Path,
) -> Result<Option<Vec<Store::Derived::Row::DerivedRowType>>, String> {
	Read_Kind(Root, Store::Derived::Kind::DerivedKindEnum::KnowledgeDCEPlan)
}

/// Read the stored state rows.
pub fn Read_State_Rows(
	Root: &Path,
) -> Result<Option<Vec<Store::Derived::Row::DerivedRowType>>, String> {
	Read_Kind(Root, Store::Derived::Kind::DerivedKindEnum::KnowledgeDCEState)
}

/// Read and rebuild the stored DCE plan; `None` when absent.
pub fn Read_Plan(Root: &Path) -> Result<Option<Value>, String> {
	match Read_Plan_Rows(Root)? {
		Some(Rows) => Ok(Value_From_Rows(&Rows)),

		None => Ok(None),
	}
}

/// Read and rebuild the stored DCE state; `None` when absent.
pub fn Read_State(Root: &Path) -> Result<Option<Value>, String> {
	match Read_State_Rows(Root)? {
		Some(Rows) => Ok(Value_From_Rows(&Rows)),

		None => Ok(None),
	}
}

/// Publish plan and state rows into one store path.
pub fn Publish_To(
	Store_Path: &Path,

	Plan: &Value,

	State: &Value,

	Plan_Digest: &str,
) -> Result<usize, String> {
	let mut Rows = Plan_Rows(Plan, Plan_Digest);

	Rows.extend(State_Rows(State, Plan_Digest));

	if let Some(Parent) = Store_Path.parent() {
		std::fs::create_dir_all(Parent).map_err(|Why| {
			format!(
				"create derived store directory {}: {Why}",
				Parent.display()
			)
		})?;
	}

	Store::Derived::Publish::Fn(Store_Path, &Rows)
}

/// Publish plan and state rows into `Target/Knowledge.redb` below `Root`.
pub fn Publish_Derived(
	Root: &Path,

	Plan: &Value,

	State: &Value,

	Plan_Digest: &str,
) -> Result<usize, String> {
	let Rows = Publish_To(&Store_Path(Root), Plan, State, Plan_Digest)?;

	let _ = Hosted::Scan::Cache::Collect_After_Write(Root);

	Ok(Rows)
}

/// Derive read-only and publish the plan/state rows to `Target/Knowledge.redb`.
pub fn Publish(Root: &Path) -> Result<usize, String> {
	let Outcome = super::Run::Fn(
		Root,
		&super::Run::Options { Write: false, Services: true },
	)?;

	let Plan_Digest =
		::Generator::KnowledgeDCE::JSON::SHA256(&Outcome.Texts.Plan);

	Publish_Derived(Root, &Outcome.Plan, &Outcome.State, &Plan_Digest)
}
