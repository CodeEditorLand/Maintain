//! # Provenance::Digest::Section::Bytes: canonical bytes of a Target/Knowledge.redb section selector

/// Canonical bytes of a `Target/Knowledge.redb#<Section>` selector whose
/// owning reader defines a stable section encoding: the protocol fact, the
/// contribution fact, the Tauri configuration fact, the VS Code schema fact,
/// every typed `Store` family table named by a `<Family>.<Table>` selector,
/// the Editor row of the derivation plan table and the contribution graph's
/// typed store tables. `None` when the selector names no such section.
///
/// The canonical bytes are both what `Section::Digest::Fn` hashes and the
/// content-addressed object payload the stage cache stores for a section
/// output; `Section::Read_Stage::Fn` and `Section::Restore_Stage::Fn` share this one
/// encoder.
pub fn Fn(
	Root: &Path,

	Path: &str,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> Option<Result<Vec<u8>, String>> {
	let Section = Path.strip_prefix("Target/Knowledge.redb#")?;

	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Bytes = match Section {
		"Upstream.VSCodeProtocol" => {
			Store::Upstream::VSCodeProtocol::Canonical_Text(&Store)
				.map(String::into_bytes)
		},

		"Upstream.Contribution" => {
			Store::Upstream::Contribution::Value(&Store).and_then(|Value| {
				serde_json::to_vec(&Value).map_err(|Why| Why.to_string())
			})
		},

		"Upstream.TauriConfig" => {
			Store::Upstream::TauriConfig::Read(&Store).and_then(|Rows| {
				serde_json::to_vec(&Rows).map_err(|Why| Why.to_string())
			})
		},

		"Upstream.VSCodeSchema" => {
			Store::Upstream::VSCodeSchema::Read(&Store).and_then(|Fact| {
				serde_json::to_vec(&Fact).map_err(|Why| Why.to_string())
			})
		},

		_ if Section.starts_with("Build.Plan.") => {
			let ID = &Section["Build.Plan.".len()..];

			if ID.is_empty() {
				return None;
			}

			Store::Build::Plan::Read(&Store).and_then(|Rows| {
				let Selected: Vec<&Store::Build::Plan::Type> =
					Rows.iter().filter(|Each| Each.ID.as_str() == ID).collect();

				serde_json::to_vec(&Selected).map_err(|Why| Why.to_string())
			})
		},

		_ if Section.starts_with("Derived") => {
			let Name = &Section["Derived".len()..];

			let Some(Kind) = Store::Derived::Kind::All()
				.into_iter()
				.find(|Kind| Kind.Name() == Name)
			else {
				return None;
			};

			let Rows = match Snapshot {
				Some(Snapshot) => Snapshot.Read(Kind),

				None => Store::Derived::Read::Fn(&Store, Kind),
			};

			let Rows = match Rows {
				Ok(Rows) => Rows,

				Err(Why) => return Some(Err(Why)),
			};

			let mut Text = String::new();

			for Row in &Rows {
				Text.push_str(&Encode_Derived_Row(Row));

				Text.push('\n');
			}

			Ok(Text.into_bytes())
		},

		_ => {
			match Family_Table(&Store, Section) {
				Some(Bytes) => Bytes,

				None => {
					let Tables =
						match crate::ContributionGraph::Facts::Store_Rows(Root)
						{
							Ok(Tables) => Tables,

							Err(Why) => return Some(Err(Why)),
						};

					let Some((_, Bytes)) =
						Tables.into_iter().find(|(Name, _)| *Name == Section)
					else {
						return None;
					};

					return Some(Ok(Bytes));
				},
			}
		},
	};

	Some(Bytes)
}

use crate::Provenance::Digest::Section::Encode_Derived_Row::Fn as Encode_Derived_Row;
use crate::Provenance::Digest::Section::Family_Table::Fn as Family_Table;
use std::path::Path;
