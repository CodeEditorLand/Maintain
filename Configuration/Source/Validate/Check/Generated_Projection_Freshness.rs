//! # Validate::Check::Generated_Projection_Freshness: generator schema canonical names and generated projection freshness
//!
//! ## Contract
//!
//! - Generator schema canonical-name validation: every CodegenContract schema
//!   type (Contract::Derive::Fn -> Output.Types) must emit its canonical Land
//!   name. A type name that matches a renamed Migration::Rename propagation row
//!   (OldName with Renamed true) is refused unless the row is Exempt or
//!   Pin_Upstream exempts the file/name pair through
//!   Migration::Rename::Is_Pinned/Upstream_Pins.
//! - Pin_Upstream exemption: Pin_Upstream names in
//!   Element/Maintain/CodegenContract/Source/Contract/Families/Definition.rs
//!   keep upstream spelling verbatim; no renamed propagation row may target a
//!   pinned file/name pair.
//! - Rename propagation rows come from `Manifest::Curated()` joined with a
//!   fresh `Derivation::SourceInventory::Derive_Snapshot(Root)` snapshot
//!   through `Migration::Rename::Propagation_Map`; snapshot or join failure
//!   fails the propagation-consuming gates closed.
//! - Generated projection freshness:
//!   Element/Common/Configuration/Source/Generated/ Contract/CrossLanguage.rs
//!   and the Element/Common/TypeScript/Generated/Contract/ CrossLanguage
//!   TypeScript projections (index, Shared, CodecRuntime and one module per
//!   contract family) must equal their fresh CodegenContract renders.
//! - Generated declaration mirrors
//!   Element/Wind/Source/Types/Rest/Generated/base/ common/uri.d.ts and
//!   Element/Sky/Source/Generated/DTO/SourceControlManagement.d.ts must contain
//!   no unexempted legacy names from Migration::Rename (Pin_Upstream names such
//!   as UriComponents/UriDto stay verbatim).
//! - MUST NOT write or hand-edit generated artifacts; freshness failures name
//!   the authorized regeneration phase (task-161) and Maintain Codegen DTO.
//! - Negative controls: Check_Schema_Names, Check_Stale_Names, Check_Fresh,
//!   Upstream_Pin_Names are pure and covered by negative-control tests.
//!
//! ## Limits
//!
//! - Static checks only; no regeneration or compile. Freshness compares
//!   rendered bytes for CodegenContract outputs and scans the two declaration
//!   mirrors for legacy rename names (their fresh render belongs to Rest/DTO
//!   generators and is regenerated in the authorized verification phase).
//! - Exact fresh generated projections are accepted from the derived
//!   SourceInventory file digest/byte-length facts when the snapshot is
//!   available; missing or stale projections fall back to the canonical text
//!   read for the unchanged diagnostics.
//! - Does not duplicate Ontology_Classification manifest validation or
//!   the rename propagation/drift laws; consumes their canonical rows.

use std::path::Path;

/// One generator schema type name observed from the authored contract schema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schema_Name {
	/// Declared type name emitted by the generator schema.
	pub Name: String,

	/// Owning contract/family label.
	pub Contract: String,
}

/// Extracts the upstream pin target names from Pin_Upstream(File, "Name")
/// calls.
pub fn Upstream_Pin_Names(Text: &str) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let mut Rest = Text;

	while let Some(Position) = Rest.find("Pin_Upstream(") {
		let After = &Rest[Position + "Pin_Upstream(".len()..];

		let Some(Close) = After.find(')') else {
			break;
		};

		let Call = &After[..Close];

		let Quoted: Vec<&str> = Call.split('"').skip(1).step_by(2).collect();

		if let Some(Name) = Quoted.get(1) {
			if !Name.is_empty() && !Out.contains(&Name.to_string()) {
				Out.push(Name.to_string());
			}
		}

		Rest = &After[Close..];
	}

	Out
}

/// Whether Name occurs in Text as a whole identifier token (ASCII boundaries).
pub fn Is_Identifier_Present(Text: &str, Name: &str) -> bool {
	let Name_Bytes = Name.as_bytes();

	if Name_Bytes.is_empty() {
		return false;
	}

	let Bytes = Text.as_bytes();

	let Boundary = |Byte: u8| !(Byte.is_ascii_alphanumeric() || Byte == b'_');

	let Last = Bytes.len().saturating_sub(Name_Bytes.len());

	for Position in 0..=Last {
		if &Bytes[Position..Position + Name_Bytes.len()] != Name_Bytes {
			continue;
		}

		let Before =
			Position.checked_sub(1).map(|Index| Bytes[Index]).unwrap_or(b' ');

		let After =
			Bytes.get(Position + Name_Bytes.len()).copied().unwrap_or(b' ');

		if Boundary(Before) && Boundary(After) {
			return true;
		}
	}

	false
}

/// Checks generator schema type names against canonical rename targets;
/// Pin_Upstream exempted file/name pairs keep upstream spelling verbatim.
pub fn Check_Schema_Names(
	Names: &[Schema_Name],

	Propagations: &[Common::Notice::Migration::Rename::PropagationMap],

	Pins: &[Common::Notice::Migration::Rename::PinUpstream],
) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	for Name in Names {
		if Name.Name.trim().is_empty() {
			Errors.push(format!("generated-projection-freshness: generator schema {} emits an empty type name", Name.Contract));

			continue;
		}

		for Row in Propagations {
			let Body = &Row.Body;

			if !Body.Renamed || Body.Exempt {
				continue;
			}

			if Body.OldName != Name.Name {
				continue;
			}

			if Common::Notice::Migration::Rename::Is_Pinned(
				Pins,
				&Body.OldPath,
				&Body.OldName,
			) {
				continue;
			}

			Errors.push(format!("generated-projection-freshness: generator schema {} emits legacy name '{}'; canonical name is '{}' (manifest row {}); Pin_Upstream exemption not declared", Name.Contract, Name.Name, Body.CanonicalName, Row.NoticeID));
		}
	}

	for Pin in Pins {
		if Pin.Body.File.trim().is_empty() || Pin.Body.Name.trim().is_empty() {
			Errors.push(String::from("generated-projection-freshness: Pin_Upstream exemption needs non-empty file and name"));

			continue;
		}

		for Row in Propagations {
			let Body = &Row.Body;

			if Body.Renamed
				&& !Body.Exempt
				&& Body.OldPath == Pin.Body.File
				&& Body.OldName == Pin.Body.Name
			{
				Errors.push(format!("generated-projection-freshness: Pin_Upstream exemption '{}' in '{}' must keep upstream spelling verbatim; manifest row {} renames it to '{}'", Pin.Body.Name, Pin.Body.File, Row.NoticeID, Body.CanonicalName));
			}
		}
	}

	Errors
}

/// Checks one generated text for unexempted legacy names from the rename
/// manifest.
pub fn Check_Stale_Names(
	Path: &str,

	Text: &str,

	Propagations: &[Common::Notice::Migration::Rename::PropagationMap],

	Pins: &[Common::Notice::Migration::Rename::PinUpstream],
) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	let mut Seen: Vec<String> = Vec::new();

	for Row in Propagations {
		let Body = &Row.Body;

		if !Body.Renamed || Body.Exempt {
			continue;
		}

		if Common::Notice::Migration::Rename::Is_Pinned(
			Pins,
			Path,
			&Body.OldName,
		) {
			continue;
		}

		if Seen.contains(&Body.OldName) {
			continue;
		}

		if Is_Identifier_Present(Text, &Body.OldName) {
			Seen.push(Body.OldName.clone());

			Errors.push(format!("generated-projection-freshness: generated projection '{Path}' still contains legacy name '{}'; canonical name is '{}'; regenerate in the authorized verification phase (task-161), never hand-edit", Body.OldName, Body.CanonicalName));
		}
	}

	Errors
}

/// Compares one generated file with its fresh render.
pub fn Check_Fresh(
	Path: &str,

	Actual: Result<String, String>,

	Fresh: &str,
) -> Option<String> {
	match Actual {
		Ok(Text) if Text == Fresh => None,

		Ok(_) => {
			Some(format!(
				"generated-projection-freshness: '{Path}' differs from its fresh render; regenerate via Maintain Codegen DTO in the authorized verification phase (task-161), never hand-edit"
			))
		},

		Err(Why) => {
			Some(format!(
				"generated-projection-freshness: '{Path}' is unreadable: {Why}"
			))
		},
	}
}

fn Read_Text(Root: &Path, Relative: &str) -> Result<String, String> {
	match Hosted::Scan::File::Text(&Root.join(Relative)) {
		Ok(Text) => Ok(Text.as_ref().to_string()),

		Err(Error) => Err(format!("{Error}")),
	}
}

/// Runs generator schema canonical-name validation and generated projection
/// freshness.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("generated-projection-freshness");

	let Pins = Common::Notice::Migration::Rename::Upstream_Pins();

	let Curated = Common::Notice::Migration::Manifest::Curated();

	let (Propagations, Snapshot) =
		match crate::Derivation::SourceInventory::Derive_Snapshot(&Root) {
			Ok(Snapshot) => {
				let Propagations =
					Common::Notice::Migration::Rename::Propagation_Map(
						&Curated, &Snapshot,
					);

				(Propagations, Some(Snapshot))
			},

			Err(Why) => (Err(Why), None),
		};

	let Definition_Path = "Element/Maintain/CodegenContract/Source/Contract/Families/Definition.rs";

	match Read_Text(&Root, Definition_Path) {
		Ok(Text) => {
			let Pin_Names = Upstream_Pin_Names(&Text);

			match &Propagations {
				Ok(Propagations) => {
					let mut Pin_Errors = 0usize;

					for Name in &Pin_Names {
						for Row in Propagations {
							let Body = &Row.Body;

							if Body.Renamed
								&& !Body.Exempt
								&& Body.OldPath == Definition_Path
								&& Body.OldName == *Name
								&& !Common::Notice::Migration::Rename::Is_Pinned(
									&Pins,
									&Body.OldPath,
									&Body.OldName,
								) {
								Pin_Errors += 1;

								Out.Error("upstream-pin-exemption", &format!("Pin_Upstream '{Name}' in Definition.rs is renamed by manifest row {} to '{}' without a Pin_Upstream exemption", Row.NoticeID, Body.CanonicalName));
							}
						}
					}

					if Pin_Errors == 0 {
						Out.Pass("upstream-pin-exemption", &format!("{} Pin_Upstream names keep upstream spelling verbatim (exempt from canonical rename)", Pin_Names.len()));
					}
				},

				Err(Why) => Out.Error(
					"upstream-pin-exemption",
					&format!("migration propagation map: {Why}"),
				),
			}
		},

		Err(Why) => {
			Out.Error(
				"upstream-pin-exemption",
				&format!("{Definition_Path}: {Why}"),
			)
		},
	}

	match ::CodegenContract::Contract::Derive::Fn(&Root) {
		Ok(Output) => {
			let Names: Vec<Schema_Name> = Output
				.Types
				.iter()
				.map(|Each| {
					Schema_Name {
						Name: Each.Name.clone(),
						Contract: Each.Contract.clone(),
					}
				})
				.collect();

			let Errors = match &Propagations {
				Ok(Propagations) => {
					Check_Schema_Names(&Names, Propagations, &Pins)
				},

				Err(Why) => vec![format!(
					"generated-projection-freshness: migration propagation map: {Why}"
				)],
			};

			if Errors.is_empty() {
				Out.Pass("schema-canonical-name", &format!("{} CodegenContract schema type names are canonical Land names (Pin_Upstream exemptions honored)", Names.len()));
			} else {
				for Error in &Errors {
					Out.Error("schema-canonical-name", Error);
				}
			}

			if !Output.Problems.is_empty() {
				Out.Info("schema-derive", &format!("CodegenContract derive reports {} problem(s) owned by DTO contract gates: {}", Output.Problems.len(), Output.Problems.join("; ")));
			}

			let mut Fresh_Count = 0usize;

			let mut Fresh_Errors = 0usize;

			let mut Check_File =
				|Path: &str, Fresh: &str, Out: &mut Report::Report| {
					let Fresh_From_Facts = match Snapshot.as_ref() {
						Some(Snapshot) => {
							crate::Derivation::SourceInventory::Query::File_Matches_Text(
								Snapshot, Path, Fresh,
							) == Some(true)
						},

						None => false,
					};

					let Actual = if Fresh_From_Facts {
						Ok(Fresh.to_string())
					} else {
						Read_Text(&Root, Path)
					};

					match Check_Fresh(Path, Actual, Fresh) {
						None => {
							Fresh_Count += 1;
						},

						Some(Error) => {
							Fresh_Errors += 1;

							Out.Error("projection-fresh", &Error);
						},
					}
				};

			Check_File(
				::CodegenContract::Contract::Render::Rust_Path::Const,
				&::CodegenContract::Contract::Render::Rust::Fn(&Output),
				&mut Out,
			);

			Check_File(
				::CodegenContract::Contract::Render::TypeScript_Path::Const,
				&::CodegenContract::Contract::Render::TypeScript::Fn(&Output),
				&mut Out,
			);

			Check_File(
				::CodegenContract::Contract::Render::TypeScript_Shared_Path::Const,
				&::CodegenContract::Contract::Render::TypeScript_Shared::Fn(
					&Output,
				),
				&mut Out,
			);

			Check_File(
				::CodegenContract::Contract::Render::TypeScript_Runtime_Path::Const,
				&::CodegenContract::Contract::Render::TypeScript_Runtime::Fn(
					&Output,
				),
				&mut Out,
			);

			for Family in ::CodegenContract::Contract::Render::Contract_Names::Fn(
				&Output.Types,
			) {
				let Path =
					::CodegenContract::Contract::Render::TypeScript_Path_Of::Fn(
						&Family,
					);

				Check_File(
					&Path,
					&::CodegenContract::Contract::Render::TypeScript_Family::Fn(
						&Output, &Family,
					),
					&mut Out,
				);
			}

			if Fresh_Errors == 0 {
				Out.Pass("projection-fresh", &format!("{} CrossLanguage generated projection(s) equal their fresh CodegenContract renders", Fresh_Count));
			}
		},

		Err(Why) => Out.Error("schema-derive", &Why),
	}

	if let Err(Why) = &Propagations {
		Out.Error(
			"projection-canonical-name",
			&format!(
				"generated-projection-freshness: migration propagation map: {Why}"
			),
		);
	}

	for Path in [
		"Element/Wind/Source/Types/Rest/Generated/base/common/uri.d.ts",
		"Element/Sky/Source/Generated/DTO/SourceControlManagement.d.ts",
	] {
		match (&Propagations, Read_Text(&Root, Path)) {
			(Ok(Propagations), Ok(Text)) => {
				let Errors =
					Check_Stale_Names(Path, &Text, Propagations, &Pins);

				if Errors.is_empty() {
					Out.Pass(
						"projection-canonical-name",
						&format!(
							"'{Path}' contains no unexempted legacy names"
						),
					);
				} else {
					for Error in &Errors {
						Out.Error("projection-canonical-name", Error);
					}
				}
			},

			(_, Ok(_)) => {},

			(_, Err(Why)) => {
				Out.Error(
					"projection-fresh",
					&format!("'{Path}' is unreadable: {Why}"),
				)
			},
		}
	}

	Out
}

#[cfg(test)]
mod Test {
	use Common::Notice::Migration::Rename::{
		Pin_Upstream,
		PropagationMap,
		PropagationMapFields,
	};

	use super::*;

	fn Propagation(
		OldName: &str,

		CanonicalName: &str,

		OldPath: &str,

		Exempt: bool,
	) -> PropagationMap {
		PropagationMap::From_Body(
			format!("Propagation/Test.{OldName}"),
			PropagationMapFields::Struct {
				OldName: OldName.to_string(),
				CanonicalName: CanonicalName.to_string(),
				Crate: String::from("Maintain"),
				Module: String::from("CodegenContract"),
				OldPath: OldPath.to_string(),
				NewPath: OldPath.to_string(),
				Renamed: OldName != CanonicalName,
				Exempt,
			},
		)
	}

	#[test]
	fn NegativeControlRejectsLegacySchemaNameAndHonorsPinUpstream() {
		let Path = "Element/Maintain/CodegenContract/Source/Contract/Families/Definition.rs";

		let Rows = vec![Propagation(
			"ITerminalDimensionsDto",
			"ITerminalDimensionsDTO",
			Path,
			false,
		)];

		let Legacy = vec![Schema_Name {
			Name: String::from("ITerminalDimensionsDto"),

			Contract: String::from("Protocol"),
		}];

		let Errors = Check_Schema_Names(&Legacy, &Rows, &[]);

		assert_eq!(Errors.len(), 1);

		assert!(Errors[0].contains("ITerminalDimensionsDTO"));

		let Canonical = vec![Schema_Name {
			Name: String::from("ITerminalDimensionsDTO"),

			Contract: String::from("Protocol"),
		}];

		assert!(Check_Schema_Names(&Canonical, &Rows, &[]).is_empty());

		let Pins = vec![Pin_Upstream(
			Path,
			"ITerminalDimensionsDto",
			"test exemption",
		)];

		assert!(Check_Schema_Names(&Legacy, &Rows, &Pins).is_empty());
	}

	#[test]
	fn NegativeControlRejectsStaleGeneratedNameAndPinnedUpstreamNameIsExempt() {
		let Path =
			"Element/Wind/Source/Types/Rest/Generated/base/common/uri.d.ts";

		let Rows = vec![
			Propagation("UriComponents", "URIComponents", Path, false),
			Propagation(
				"ITerminalDimensionsDto",
				"ITerminalDimensionsDTO",
				Path,
				false,
			),
		];

		let Text = "export interface UriComponents {}
export interface ITerminalDimensionsDto {}";
		let Errors = Check_Stale_Names(Path, Text, &Rows, &[]);

		assert_eq!(Errors.len(), 2);

		let Pins = vec![Pin_Upstream(Path, "UriComponents", "upstream mirror")];

		let Errors = Check_Stale_Names(Path, Text, &Rows, &Pins);

		assert_eq!(Errors.len(), 1);

		assert!(Errors[0].contains("ITerminalDimensionsDto"));
	}

	#[test]
	fn NegativeControlRejectsStaleFreshness() {
		assert!(Check_Fresh("x", Ok(String::from("old")), "new").is_some());

		assert!(Check_Fresh("x", Ok(String::from("new")), "new").is_none());

		assert!(
			Check_Fresh("x", Err(String::from("missing")), "new").is_some()
		);
	}

	#[test]
	fn UpstreamPinNamesReadsPinTargets() {
		let Text = "Pin_Upstream(Protocol, \"TerminalLaunchConfig\") Pin_Upstream(Protocol, \"ITerminalDimensionsDto\")";

		assert_eq!(
			Upstream_Pin_Names(Text),
			vec![
				String::from("TerminalLaunchConfig"),
				String::from("ITerminalDimensionsDto")
			]
		);
	}
}

use ::ValidateModel::{Options, Report};
