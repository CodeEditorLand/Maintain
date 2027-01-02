//! # Validate::Check::DTO_Contracts: DTO manifest structure and freshness
//!
//! ## Contract
//!
//! - Validates the two typed DTO manifest tables without a build:
//!   - `DeriveDTO::DTO::Manifest::Family::Const` (the Common family table):
//!     Schema 1, unique family names, every family Source exists, Structs is a
//!     non-empty list, every Output (Sky `.d.ts`, Mountain `.rs`) exists, is
//!     named after the family and is produced by exactly one family.
//!   - `DeriveDTO::DTO::Manifest::{Mapped, Pending, Allow}::Const` (the
//!     Mountain classification tables): Schema 1; every Mapped, Pending and
//!     Allow row names an existing source file, a valid Struct kind
//!     (`Struct`/`Enum`), non-empty Common/Family/Missing/Owner/Reason fields;
//!     paths are unique within a section and disjoint across sections; Mapped
//!     Mode is `Adapt` or `Alias`.
//! - `MUST` collect every problem in a manifest and report all of them
//!   (Mountain caps at 60 rows plus a bounded sample).
//! - Derives the canonical Common DTO project from the Rust sources
//!   (`DeriveDTO::DTO::Derive::Surface::Fn`) and checks every struct field and
//!   enum variant for an empty wire name, a duplicate wire name (serde casing
//!   or rename collision), a redundant alias, and an alias that collides with
//!   another field's canonical name or alias. It then derives
//!   `Derivation::DTO::Domain` and hands one shared
//!   `Hosted::Derivation::Drift::Declaration::Struct` over `Domain::Artifacts`, the
//!   derivation findings and the fresh certificate to the drift engine, so
//!   every generated Sky declaration, cross-language module and the checked-in
//!   certificate must equal a fresh derivation from source. The shared
//!   `Provenance::Digest::Certificate::Resolve_Certificate_Row::Fn` resolver handles
//!   generator-owned certificate input rows.
//! - `MUST NOT` write or regenerate anything; generator parity remains with
//!   Maintain's `CodegenCheck` gate (folded classification/DTO freshness), and stale
//!   outputs report the exact `Maintain Codegen DTO` command.
//!
//! ## Limits
//!
//! - Does not regenerate outputs; freshness is reported as an error row.
//! - Type shapes are compared through the rendered bytes of the canonical
//!   domain, not through an independent TypeScript AST walk.
//! - The manifest tables are typed Rust owned by `DeriveDTO::DTO::Manifest`;
//!   the checks cover source/output existence and cross-row invariants, not
//!   JSON shape.

/// Check one typed classification row against the source tree and its
/// section's uniqueness rules.
fn Check_Row(
	Section: &'static str,

	Index: usize,

	Path: &str,

	Struct: &str,

	Extra: &[(&str, &str)],

	Root: &Path,

	Seen: &mut BBTreeSet<String>,

	Path_Owners: &mut BBTreeMap<String, &'static str>,

	Problems: &mut Vec<String>,
) {
	let Where = match Path.trim().is_empty() {
		false => format!("{Section}[{Index}] ({Path})"),

		true => format!("{Section}[{Index}]"),
	};

	if Path.trim().is_empty() {
		Problems.push(format!("{Where}: Path must be a non-empty string"));

		return;
	}

	if !Is_File(&Root.join(Path)) {
		Problems.push(format!("{Where}: source file does not exist"));
	}

	if !{
		let Eliminated: &[&str] = &["Enum", "Struct"];

		Eliminated
	}
	.contains(&Struct)
	{
		Problems
			.push(format!("{Where}: Struct '{Struct}' must be Struct or Enum"));
	}

	for (Field, Value) in Extra {
		if Value.trim().is_empty() {
			Problems
				.push(format!("{Where}: {Field} must be a non-empty string"));
		}
	}

	if Section == "Mapped" {
		let mut Mode = "";

		for (Field, Value) in Extra {
			if *Field == "Mode" {
				Mode = *Value;
			}
		}

		if !{
			let Eliminated: &[&str] = &["Adapt", "Alias"];

			Eliminated
		}
		.contains(&Mode)
		{
			Problems
				.push(format!("{Where}: Mode '{Mode}' must be Adapt or Alias"));
		}
	}

	if !Seen.insert(Path.to_string()) {
		Problems.push(format!("{Where}: duplicate path in {Section}"));
	}

	match Path_Owners.entry(Path.to_string()) {
		bbtree::unsync::bbtree_map::Entry::Occupied(Entry) => {
			Problems.push(format!(
				"{Where}: path already listed in {}",
				Entry.get()
			));
		},

		bbtree::unsync::bbtree_map::Entry::Vacant(Entry) => {
			Entry.insert(Section);
		},
	}
}

/// Check one item's canonical wire names and deserialisation aliases.
fn Check_Names(
	Where: &str,

	Entries: &[(String, String, Vec<String>)],

	Problems: &mut Vec<String>,
) {
	let mut Canonical: BBTreeMap<String, String> = BBTreeMap::new();

	for (Rust, Wire, _) in Entries {
		if Wire.is_empty() {
			Problems.push(format!("{Where}.{Rust}: wire name is empty"));

			continue;
		}

		if let Some(Other) = Canonical.insert(Wire.clone(), Rust.clone()) {
			Problems.push(format!(
				"{Where}: wire name `{Wire}` collides between `{Other}` and `{Rust}`"
			));
		}
	}

	let mut Aliases: BBTreeMap<String, String> = BBTreeMap::new();

	for (Rust, Wire, List) in Entries {
		for Alias in List {
			if Alias.is_empty() {
				Problems.push(format!("{Where}.{Rust}: alias is empty"));

				continue;
			}

			if Alias == Wire {
				Problems.push(format!(
					"{Where}.{Rust}: alias `{Alias}` repeats the canonical wire name"
				));
			}

			if let Some(Other) = Canonical.get(Alias) {
				if Other != Rust {
					Problems.push(format!(
						"{Where}: alias `{Alias}` on `{Rust}` collides with the wire name of `{Other}`"
					));
				}
			}

			if let Some(Other) = Aliases.insert(Alias.clone(), Rust.clone()) {
				if Other != *Rust {
					Problems.push(format!(
						"{Where}: alias `{Alias}` is claimed by both `{Other}` and `{Rust}`"
					));
				}
			}
		}
	}
}

/// Run the DTO manifest checks; returns a report.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("dto-contracts");

	// ---- 1. Common family table ---------------------------------------------

	{
		let Families = ::DeriveDTO::DTO::Manifest::Family::Const;

		let Schema = ::DeriveDTO::DTO::Manifest::Family_Manifest::Schema;

		let mut Problems: Vec<String> = Vec::new();

		if Schema != 1 {
			Problems.push(format!("Schema must be 1, found {Schema}"));
		}

		let mut Seen_Names: BBTreeSet<&str> = BBTreeSet::new();

		let mut Seen_Outputs: BBTreeMap<&str, &str> = BBTreeMap::new();

		let mut Output_Count: usize = 0;

		for (Index, Family) in Families.iter().enumerate() {
			let Where = match Family.Name.trim().is_empty() {
				false => format!("Families[{Index}] ({})", Family.Name),

				true => format!("Families[{Index}]"),
			};

			if Family.Name.trim().is_empty() {
				Problems
					.push(format!("{Where}: Name must be a non-empty string"));

				continue;
			}

			if !Seen_Names.insert(Family.Name) {
				Problems.push(format!("{Where}: duplicate family name"));
			}

			if Family.Source.trim().is_empty()
				|| !Is_File(&Root.join(Family.Source))
			{
				Problems.push(format!(
					"{Where}: Source '{}' does not exist",
					Family.Source
				));
			}

			if Family.Structs.is_empty()
				|| Family.Structs.iter().any(|Each| Each.trim().is_empty())
			{
				Problems.push(format!(
					"{Where}: Structs must be a non-empty array of names"
				));
			}

			for (Target, Path) in [
				("Sky", Family.Outputs.Sky),
				("Mountain", Family.Outputs.Mountain),
			] {
				Output_Count += 1;

				if Path.trim().is_empty() {
					Problems.push(format!(
						"{Where}: Outputs.{Target} must be a non-empty path"
					));

					continue;
				}

				if !Is_File(&Root.join(Path)) {
					Problems.push(format!(
						"{Where}: generated output {Path} is missing"
					));

					continue;
				}

				let Base = Path.rsplit('/').next().unwrap_or("");

				if Base != format!("{}.d.ts", Family.Name)
					&& Base != format!("{}.rs", Family.Name)
				{
					Problems.push(format!(
						"{Where}: output {Path} is not named after family '{}'",
						Family.Name
					));
				}

				if let Some(Owner) = Seen_Outputs.insert(Path, Family.Name) {
					Problems.push(format!(
						"{Where}: output {Path} is also produced by family '{Owner}'"
					));
				}
			}
		}

		Report.Info(
			"Common DTO inventory",
			&format!(
				"{} families, {Output_Count} generated outputs",
				Families.len()
			),
		);

		if Problems.is_empty() {
			Report.Pass(
				"Common DTO family table is structurally valid and every generated output exists",

				"",
			);
		} else {
			for Problem in &Problems {
				Report.Error("Common DTO manifest", Problem);
			}
		}
	}

	// ---- 2. Mountain classification tables ---------------------------------

	{
		let Schema = ::DeriveDTO::DTO::Manifest::Classification::Schema;

		let mut Problems: Vec<String> = Vec::new();

		if Schema != 1 {
			Problems.push(format!("Schema must be 1, found {Schema}"));
		}

		let mut Path_Owners: BBTreeMap<String, &'static str> = BBTreeMap::new();

		let Mapped = ::DeriveDTO::DTO::Manifest::Mapped::Const;

		{
			let mut Seen: BBTreeSet<String> = BBTreeSet::new();

			for (Index, Row) in Mapped.iter().enumerate() {
				Check_Row(
					"Mapped",
					Index,
					Row.Path,
					Row.Struct,
					&[("Common", Row.Common), ("Mode", Row.Mode)],
					&Root,
					&mut Seen,
					&mut Path_Owners,
					&mut Problems,
				);
			}

			Report.Info("Mapped rows", &format!("{} checked", Mapped.len()));
		}

		let Pending = ::DeriveDTO::DTO::Manifest::Pending::Const;

		{
			let mut Seen: BBTreeSet<String> = BBTreeSet::new();

			for (Index, Row) in Pending.iter().enumerate() {
				Check_Row(
					"Pending",
					Index,
					Row.Path,
					Row.Struct,
					&[
						("Family", Row.Family),
						("Missing", Row.Missing),
						("Owner", Row.Owner),
					],
					&Root,
					&mut Seen,
					&mut Path_Owners,
					&mut Problems,
				);
			}

			Report.Info("Pending rows", &format!("{} checked", Pending.len()));
		}

		let Allow = ::DeriveDTO::DTO::Manifest::Allow::Const;

		{
			let mut Seen: BBTreeSet<String> = BBTreeSet::new();

			for (Index, Row) in Allow.iter().enumerate() {
				Check_Row(
					"Allow",
					Index,
					Row.Path,
					Row.Struct,
					&[("Reason", Row.Reason)],
					&Root,
					&mut Seen,
					&mut Path_Owners,
					&mut Problems,
				);
			}

			Report.Info("Allow rows", &format!("{} checked", Allow.len()));
		}

		if Problems.is_empty() {
			Report.Pass(
				"The Mountain DTO classification tables are valid, disjoint and every source path exists",

				"",
			);
		} else {
			for Problem in Problems.iter().take(60) {
				Report.Error("Mountain DTO manifest", Problem);
			}

			if Problems.len() > 60 {
				Report.Error(
					"Mountain DTO manifest",
					&format!(
						"… +{} more: {}",
						Problems.len() - 60,
						Sample(&Problems[60..], 8)
					),
				);
			}
		}
	}

	// ---- 3. Canonical Rust DTO contract and generated freshness ------------

	match ::DeriveDTO::DTO::Derive::Surface::Fn::Fn(&Root) {
		Err(Error) => {
			Report.Error("derive Common DTO contract", &Error);
		},

		Ok(Project) => {
			let mut Problems: Vec<String> = Vec::new();

			let mut Fields: usize = 0;

			let mut Variants: usize = 0;

			for Family in &Project.Families {
				for Item in &Family.Items {
					let Where = format!("{}.{}", Family.Name, Item.Name);

					match Item.Kind {
						::DeriveDTO::DTO::Model::Item_Kind::ModelItem_Kind::Struct => {
							Fields += Item.Fields.len();

							let Entries:Vec<(String, String, Vec<String>)> =
								Item.Fields
									.iter()
									.map(|Field| {
										if Field.Optional && Field.Nullable {
											Problems.push(format!(
												"{Where}.{}: optional and nullable are both set",

												Field.Wire_Name
											));
										}

										(
											Field.Rust_Name.clone(),

											Field.Wire_Name.clone(),

											Field.Aliases.clone(),
										)
									})
									.collect();

							Check_Names(&Where, &Entries, &mut Problems);
						},

						::DeriveDTO::DTO::Model::Item_Kind::ModelItem_Kind::Enum => {
							Variants += Item.Variants.len();

							Check_Names(
								&Where,

								&{
									let Eliminated:Vec<(
										String,

										String,

										Vec<String>,
									)> = Item
										.Variants
										.iter()
										.map(|Variant| {
											(
												Variant.Rust_Name.clone(),

												Variant.Wire_Name.clone(),

												Variant.Aliases.clone(),
											)
										})
										.collect();

									Eliminated
								},

								&mut Problems,
							);
						},
					}
				}
			}

			Report.Info(
				"Common DTO contract",
				&format!(
					"{} families, {Fields} struct fields, {Variants} enum variants",
					Project.Families.len()
				),
			);

			if Problems.is_empty() {
				Report.Pass(
					"Common DTO wire names and serde aliases are unique and well-formed",
					"",
				);
			} else {
				for Problem in Problems.iter().take(60) {
					Report.Error("Common DTO contract", Problem);
				}

				if Problems.len() > 60 {
					Report.Error(
						"Common DTO contract",
						&format!(
							"… +{} more: {}",
							Problems.len() - 60,
							Sample(&Problems[60..], 8)
						),
					);
				}
			}

			let Input = ::CodegenDTO::Derivation::DTO::Input::New(Root.clone());

			match Hosted::Derivation::Machine::New()
				.Derive::<::CodegenDTO::Derivation::DTO::Domain>(&Input)
			{
				Err(Why) => {
					Report.Error(
						"check generated DTO freshness",
						&Why.to_string(),
					);
				},

				Ok(Outcome) => {
					let Generator =
						::CodegenDTOModel::Model::Provenance_Generator();

					let Declaration =
						Hosted::Derivation::Drift::Declaration::Struct::New(
							&Root, &Generator,
						)
						.With_Label("dto artifact")
						.With_Outputs(
							<::CodegenDTO::Derivation::DTO::Domain as Hosted::Derivation::Domain>::Artifacts(
								&Input,

								&Outcome.Value,
							),
						)
						.With_Scopes(&[
							"Element/Sky/Source/Generated/DTO",

							"Element/Common/TypeScript/Generated/Contract",

							"Element/Common/Configuration/Source/Generated/Contract",
						])
						.With_Findings(&Outcome.Findings)
						.With_Certificate(
							::CodegenDTO::Derivation::DTO::Certificate_Path,
						)
						.With_Fresh_Certificate(Outcome.Certificate.clone());

					let Findings = crate::Validate::Certificate::Verify_With(
						&Declaration,

						::Generator::Provenance::Digest::Certificate::Resolve_Certificate_Row::Fn(
							&Outcome.Certificate,

							&Root,
						),
					)
					.Findings;

					if Findings.is_empty() {
						Report.Pass(
							"Generated Sky DTO declarations, Mountain aliases and certificate match the canonical Rust DTO contract",

							"",
						);
					} else {
						for Finding in Findings {
							Report.Error(
								"Generated DTO output is stale or missing",
								&Finding.Detail,
							);
						}
					}
				},
			}
		},
	}

	Report
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::ValidateModel::{
	Options,
	Report,
	Repository::{Is_File, Sample},
};
