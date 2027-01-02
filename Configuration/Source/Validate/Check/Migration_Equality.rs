//! # Validate::Check::Migration_Equality: double-write equality checkpoint for the Ontology Migration conversion
//!
//! ## Contract
//!
//! - Seals the 20 pre-migration static inventory shards (10 `Manifest` + 10
//!   `Modules`): each `SHARD_SEALS` row binds one shard file's SHA-256, byte
//!   size, line count and static row count; `Run` re-reads every shard through
//!   `Hosted::Scan::File::{Digest,Text}` and the canonical `Manifest::SHARDS` /
//!   `Modules::SHARDS` row counts and fails closed when any byte or row moved.
//! - Derives one fresh `Carrier::Ontology::Migration::Inventory::Snapshot` from
//!   the root (`Derivation::SourceInventory::Derive_Snapshot`, read-only; nothing
//!   is published) and compares it row-by-row with the legacy authored rows:
//!   `Manifest::Iter` rows (ID -> derived declaration: Path, Declaration,
//!   Origin, Name), `Modules::Iter` rows (Path -> derived file Origin and
//!   relative inline module paths; Classification must be `NamespaceModule` and
//!   NewPath must be `None` on every row) and `Manifest::Curated()` (one curated
//!   row per legacy row with identical ID, CanonicalName, NewPath,
//!   Classification, Dependencies and Fields; NewPath override parity exact).
//! - Old rows may be stale but only when documented: `Removed`/`Deprecated`
//!   classification status, `NewPath` pin resolving to a derived declaration in
//!   the pinned file, old path missing on disk, outside the rs/ts inventory
//!   language set, or the declaration moved (same crate and declared name in the
//!   derived inventory). Field drift on a row that still resolves by ID (OldPath
//!   / Declaration / Origin differ while ID and Name hold) is documented with
//!   its field reasons; an undocumented manifest-only row, an ID/name invariant
//!   break, a module-only row whose path exists or module variance is an error.
//!   Documented rows are published as `Info` rows; derived-only declarations and
//!   files are accepted and counted.
//! - `Run` is registered in `Validate/Check.rs` and `Registry::Validators::Fn`
//!   as `migration-conversion-equality`; unit test and negative control
//!   `NegativeControlRejectsUndocumentedManifestAndModuleDrift`.
//! - The gate is the migration checkpoint before tasks 164..167 batch-migrate
//!   the Manifest shard data and task 168 retires the Modules shards; it binds
//!   the pre-migration shard bytes, so it is updated or retired together with
//!   those batches.
//!
//! ## Limits
//!
//! - Static comparison only: no shard edit, no curated/derived row rewrite, no
//!   redb publication and no compiler/regeneration step. The exact row listing
//!   is emitted by the authorized `cargo run -q -p Maintain -- Validate --Only
//!   migration-conversion-equality` run.

/// One sealed pre-migration inventory shard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShardSeal {
	/// Shard family: `Manifest` or `Modules`.
	pub Kind: &'static str,

	/// Shard id (`CommonCore`, ...).
	pub Owner: &'static str,

	/// Forward-slash Land-root-relative shard path.
	pub Path: &'static str,

	/// SHA-256 of the shard file bytes.
	pub SHA256: &'static str,

	/// Exact shard file size in bytes.
	pub Bytes: u64,

	/// Exact shard line count (`str::lines`).
	pub Lines: usize,

	/// Exact static row count (`ShardRow::Len` / `ModuleShardRow::Len`).
	pub Rows: usize,
}

/// Sealed pre-migration shards: 10 `Manifest` and 10 `Modules` shard files in
/// `Manifest::SHARDS` / `Modules::SHARDS` order.
pub static SHARD_SEALS: &[ShardSeal] = &[
	ShardSeal { Kind: "Manifest", Owner: "CommonCore", Path: "Substrate/Carrier/Source/Ontology/Migration/Manifest/CommonCore.rs", SHA256: "1fcd8ff10527954c2e3fba2d6411c0e2dc4def99fbb360d99eabccb9511796d5", Bytes: 108692, Lines: 5824, Rows: 282 },
	ShardSeal { Kind: "Manifest", Owner: "Common", Path: "Substrate/Carrier/Source/Ontology/Migration/Manifest/Common.rs", SHA256: "5ec75672aa9b35328b3a9ba769f7950de947b7fd415d36b8f7c46ed900ebca6f", Bytes: 360302, Lines: 17084, Rows: 840 },
	ShardSeal { Kind: "Manifest", Owner: "CarrierCore", Path: "Substrate/Carrier/Source/Ontology/Migration/Manifest/CarrierCore.rs", SHA256: "dc59787303e5666122bd1c7ae6c3c24ef9ece9e5b0f19539fb84599572d640e4", Bytes: 120048, Lines: 6595, Rows: 300 },
	ShardSeal { Kind: "Manifest", Owner: "Substrate", Path: "Substrate/Carrier/Source/Ontology/Migration/Manifest/Substrate.rs", SHA256: "5a5e18b4200e882204d3c24a7622c28c65831e9b43a13278dba2d7f715f793c6", Bytes: 509786, Lines: 27601, Rows: 1372 },
	ShardSeal { Kind: "Manifest", Owner: "Maintain", Path: "Substrate/Carrier/Source/Ontology/Migration/Manifest/Maintain.rs", SHA256: "7af5c6b9b3040897dd29d2501499f51f16a10b95a3e0dc4e4f5511bb7182fb64", Bytes: 787165, Lines: 41481, Rows: 2051 },
	ShardSeal { Kind: "Manifest", Owner: "Rest", Path: "Substrate/Carrier/Source/Ontology/Migration/Manifest/Rest.rs", SHA256: "27989af22aff7a6510ca49e51fae6990210e5b907ae9c0c0934e96bbe0abab03", Bytes: 191508, Lines: 9876, Rows: 477 },
	ShardSeal { Kind: "Manifest", Owner: "Mountain", Path: "Substrate/Carrier/Source/Ontology/Migration/Manifest/Mountain.rs", SHA256: "10eb125622439eb01c5f833eb90a7d3ea16daa17e7678d48d6f5cc38088f2601", Bytes: 505180, Lines: 22366, Rows: 1080 },
	ShardSeal { Kind: "Manifest", Owner: "Elements", Path: "Substrate/Carrier/Source/Ontology/Migration/Manifest/Elements.rs", SHA256: "e34a6393fc8b6eeabd98085298f7027ff28ba30c5704de400023f377cd7abb2c", Bytes: 298629, Lines: 14080, Rows: 666 },
	ShardSeal { Kind: "Manifest", Owner: "TypeScript", Path: "Substrate/Carrier/Source/Ontology/Migration/Manifest/TypeScript.rs", SHA256: "5a52d0d1d8556270e3208d2947ba098ffec6aac7b2918a2ef17f7a1a6f2b45f5", Bytes: 416768, Lines: 20224, Rows: 1002 },
	ShardSeal { Kind: "Manifest", Owner: "Generated", Path: "Substrate/Carrier/Source/Ontology/Migration/Manifest/Generated.rs", SHA256: "0676ae863b05f61befb9951176365c0f6d88832f30ed23555ebce1ccca76c378", Bytes: 74450, Lines: 3662, Rows: 185 },
	ShardSeal { Kind: "Modules", Owner: "CommonCore", Path: "Substrate/Carrier/Source/Ontology/Migration/Modules/CommonCore.rs", SHA256: "4900029edad3fbca00314c7e9259ba988875472a8572f35cdf81cc10935de54b", Bytes: 4003, Lines: 197, Rows: 11 },
	ShardSeal { Kind: "Modules", Owner: "Common", Path: "Substrate/Carrier/Source/Ontology/Migration/Modules/Common.rs", SHA256: "cb66a246ad178637e3cf9148c55da432cb2e4e61476d2db321301e1790fa7838", Bytes: 113851, Lines: 5862, Rows: 436 },
	ShardSeal { Kind: "Modules", Owner: "CarrierCore", Path: "Substrate/Carrier/Source/Ontology/Migration/Modules/CarrierCore.rs", SHA256: "a78bf61198a941707bf79714fbb30d3c1f82248bb205462de393746ac9882bfd", Bytes: 13240, Lines: 676, Rows: 47 },
	ShardSeal { Kind: "Modules", Owner: "Substrate", Path: "Substrate/Carrier/Source/Ontology/Migration/Modules/Substrate.rs", SHA256: "6a9219564f9543dfdb8a52247bf54efccfb099683191ac59e533c0c85bfa15fd", Bytes: 281656, Lines: 16009, Rows: 1218 },
	ShardSeal { Kind: "Modules", Owner: "Maintain", Path: "Substrate/Carrier/Source/Ontology/Migration/Modules/Maintain.rs", SHA256: "c8389f9cc493947e4a897677d91859c6e772dc3b9a8f8a1be259b47ce2d2e885", Bytes: 303439, Lines: 16645, Rows: 1244 },
	ShardSeal { Kind: "Modules", Owner: "Rest", Path: "Substrate/Carrier/Source/Ontology/Migration/Modules/Rest.rs", SHA256: "cd580913bd8b7fb07c7dcb437f32165c21e043edb56b5a0288eded957a0b9141", Bytes: 156511, Lines: 8747, Rows: 655 },
	ShardSeal { Kind: "Modules", Owner: "Mountain", Path: "Substrate/Carrier/Source/Ontology/Migration/Modules/Mountain.rs", SHA256: "3676303eebfd51b6a4ea698cf40e26ebc9a5089526f717602c10d5fb61790851", Bytes: 540753, Lines: 26067, Rows: 1975 },
	ShardSeal { Kind: "Modules", Owner: "Elements", Path: "Substrate/Carrier/Source/Ontology/Migration/Modules/Elements.rs", SHA256: "5178525740042a504c6388b76ee1dc498b4b0ef439a6f090c4af7055f25fab12", Bytes: 300933, Lines: 15684, Rows: 1179 },
	ShardSeal { Kind: "Modules", Owner: "TypeScript", Path: "Substrate/Carrier/Source/Ontology/Migration/Modules/TypeScript.rs", SHA256: "1d41ecb929b0df546e97d419fa689082e4bd277cd13b217cea800114f1e8a0d4", Bytes: 619, Lines: 15, Rows: 0 },
	ShardSeal { Kind: "Modules", Owner: "Generated", Path: "Substrate/Carrier/Source/Ontology/Migration/Modules/Generated.rs", SHA256: "69376b4b36de8894f1146c7ca9ae46b8142c4ff8d5c339182cc2d28a166b2ba2", Bytes: 15364, Lines: 740, Rows: 48 },
];

/// One legacy row accepted with a recorded documentation reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentedRow {
	/// Legacy row key (manifest ID or module file path).
	pub Key: String,

	/// Deterministic documentation reason.
	pub Reason: String,
}

/// Result of the row-by-row double-write comparison.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EqualityReport {
	/// Undocumented mismatches and structural failures.
	pub Errors: Vec<String>,

	/// Legacy manifest rows compared.
	pub Manifest_Total: usize,

	/// Legacy manifest rows whose derived declaration matched every field.
	pub Manifest_Equal: usize,

	/// Legacy manifest rows found by ID but with a different path/kind/origin/name.
	pub Manifest_Changed: usize,

	/// Legacy manifest rows with no derived declaration at the legacy ID.
	pub Manifest_Only: usize,

	/// Changed/manifest-only legacy rows accepted with a reason.
	pub Manifest_Documented: Vec<DocumentedRow>,

	/// Curated rows projected from the legacy rows.
	pub Curated_Total: usize,

	/// Curated rows equal to the legacy row projection.
	pub Curated_Equal: usize,

	/// Curated non-`None` NewPath overrides (`ID -> pin`).
	pub Curated_Overrides: Vec<String>,

	/// Whether curated NewPath overrides match the legacy overrides exactly.
	pub NewPath_Parity: bool,

	/// Legacy NewPath pins that resolve to no derived declaration (`ID -> pin`).
	pub NewPath_Unresolved: Vec<String>,

	/// Derived file rows in the snapshot.
	pub Derived_Files: usize,

	/// Derived module rows in the snapshot.
	pub Derived_Modules: usize,

	/// Derived declaration rows in the snapshot.
	pub Derived_Declarations: usize,

	/// Derived test rows in the snapshot.
	pub Derived_Tests: usize,

	/// Derived declarations absent from the legacy manifest (accepted).
	pub Derived_Only: usize,

	/// Legacy module rows compared.
	pub Module_Total: usize,

	/// Legacy module rows equal to the derived file origin and inline modules.
	pub Module_Equal: usize,

	/// Legacy module rows with a different origin or inline module list.
	pub Module_Changed: usize,

	/// Legacy module rows whose path is absent from the derived files.
	pub Module_Only: usize,

	/// Changed/module-only legacy rows accepted with a reason.
	pub Module_Documented: Vec<DocumentedRow>,

	/// Module rows whose Classification is not the derived `NamespaceModule`.
	pub Module_Classification_Variance: usize,

	/// Module rows carrying a curated NewPath override.
	pub Module_NewPath_Variance: usize,
}

/// Old declared type name: last `::` segment of one ID without `#n` suffix.
fn Old_Name(ID: &str) -> &str {
	let Tail = match ID.rfind("::") {
		Some(Index) => &ID[Index + 2..],

		None => ID,
	};

	match Tail.find('#') {
		Some(Index) => &Tail[..Index],

		None => Tail,
	}
}

/// Crate name: first `::` segment of one ID.
fn Crate_Of(ID: &str) -> &str {
	match ID.find("::") {
		Some(Index) => &ID[..Index],

		None => ID,
	}
}

/// Whether one legacy path belongs to the rs/ts inventory language set.
fn Is_Inventory_Language(Path: &str) -> bool {
	Path.ends_with(".rs") || Path.ends_with(".ts")
}

/// Compares legacy Manifest/Modules/curated rows with one derived snapshot.
pub fn Compare(
	Manifest_Rows: &[MigrationEntry::Struct],

	Curated_Rows: &[CuratedEntry::Struct],

	Module_Rows: &[ModuleFileRow::Struct],

	Snapshot: &Snapshot::Struct,

	Old_Path_Exists: &dyn Fn(&str) -> bool,
) -> EqualityReport {
	let mut Report = EqualityReport::default();

	Report.Manifest_Total = Manifest_Rows.len();

	Report.Curated_Total = Curated_Rows.len();

	Report.Module_Total = Module_Rows.len();

	Report.Derived_Files = Snapshot.Files.len();

	Report.Derived_Modules = Snapshot.Modules.len();

	Report.Derived_Declarations = Snapshot.Declarations.len();

	Report.Derived_Tests = Snapshot.Tests.len();

	if Curated_Rows.len() != Manifest_Rows.len() {
		Report.Errors.push(format!(
			"migration-conversion-equality: curated rows {} differ from legacy manifest rows {}",
			Curated_Rows.len(),
			Manifest_Rows.len()
		));
	}

	let Pairs = Manifest_Rows.len().min(Curated_Rows.len());

	for Index in 0..Pairs {
		let Legacy = &Manifest_Rows[Index];

		let Curated = &Curated_Rows[Index];

		let Expected = CuratedEntry::Struct::From_Legacy(Legacy);

		if *Curated == Expected {
			Report.Curated_Equal += 1;
		} else {
			Report.Errors.push(format!(
				"migration-conversion-equality: curated row {Index} (`{}`) does not preserve the legacy row decisions",
				Legacy.ID
			));
		}

		if let Some(Pin) = Legacy.NewPath {
			Report
				.Curated_Overrides
				.push(format!("{} -> {Pin}", Legacy.ID));
		}
	}

	let Legacy_Pins: Vec<(usize, &str, &str)> = Manifest_Rows
		.iter()
		.enumerate()
		.filter_map(|(Index, Each)| {
			Each.NewPath.map(|Pin| (Index, Each.ID, Pin))
		})
		.collect();

	let Curated_Pins: Vec<(usize, &str, &str)> = Curated_Rows
		.iter()
		.enumerate()
		.filter_map(|(Index, Each)| {
			Each.NewPath.map(|Pin| (Index, Each.ID, Pin))
		})
		.collect();

	Report.NewPath_Parity = Legacy_Pins == Curated_Pins;

	if !Report.NewPath_Parity {
		Report.Errors.push(format!(
			"migration-conversion-equality: curated NewPath overrides ({}) differ from legacy manifest overrides ({})",
			Curated_Pins.len(),
			Legacy_Pins.len()
		));
	}

	let mut Derived_By_ID: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Derived_By_Name: BBTreeMap<String, &str> = BBTreeMap::new();

	for (Index, Declaration) in Snapshot.Declarations.iter().enumerate() {
		Derived_By_ID.insert(Declaration.TypeID.clone(), Index);

		let Name_Key = format!("{}::{}", Declaration.Crate, Declaration.Name);

		if !Derived_By_Name.contains_key(Name_Key.as_str()) {
			Derived_By_Name.insert(Name_Key, Declaration.Path.as_str());
		}
	}

	let mut Found_By_ID = 0usize;

	for Legacy in Manifest_Rows {
		let Status = match Classification::Get(Legacy.Classification) {
			Some(Group) => Group.Status,

			None => {
				Report.Errors.push(format!(
					"migration-conversion-equality: manifest row `{}` references unknown classification `{}`",
					Legacy.ID, Legacy.Classification
				));

				continue;
			},
		};

		let Allowed_By_Status = matches!(
			Status,
			MigrationStatus::Enum::Removed
				| MigrationStatus::Enum::Deprecated
		);

		let Old_Path_Present = Old_Path_Exists(Legacy.OldPath);

		let Found = Derived_By_ID
			.get(Legacy.ID)
			.copied()
			.map(|Index| &Snapshot.Declarations[Index]);

		let Pin_Resolved = match Legacy.NewPath {
			Some(Pin) => {
				!Snapshot
					.Find_Declaration(Pin, Legacy.CanonicalName)
					.is_empty()
					|| !Snapshot
						.Find_Declaration(Pin, Old_Name(Legacy.ID))
						.is_empty()
			},

			None => false,
		};

		if let Some(Derived) = Found {
			Found_By_ID += 1;

			let mut Differences: Vec<String> = Vec::new();

			if Derived.Path.as_str() != Legacy.OldPath {
				Differences.push(format!(
					"OldPath `{}` != derived `{}`",
					Legacy.OldPath, Derived.Path
				));
			}

			if Derived.Declaration != Legacy.Declaration {
				Differences.push(format!(
					"Declaration `{}` != derived `{}`",
					Legacy.Declaration.As_Str(),
					Derived.Declaration.As_Str()
				));
			}

			if Derived.Origin != Legacy.Origin {
				Differences.push(format!(
					"Origin `{}` != derived `{}`",
					Legacy.Origin.As_Str(),
					Derived.Origin.As_Str()
				));
			}

			if Derived.Name.as_str() != Old_Name(Legacy.ID) {
				Differences.push(format!(
					"Name `{}` != derived `{}`",
					Old_Name(Legacy.ID),
					Derived.Name
				));
			}

			let Name_Drift = Derived.Name.as_str() != Old_Name(Legacy.ID);

			if Differences.is_empty() {
				Report.Manifest_Equal += 1;
			} else if Name_Drift {
				Report.Manifest_Changed += 1;

				Report.Errors.push(format!(
					"migration-conversion-equality: manifest row `{}` resolved by ID to a declaration named `{}` (ID/name invariant broken)",
					Legacy.ID, Derived.Name
				));
			} else {
				Report.Manifest_Changed += 1;

				let Pinned_To_Derived = matches!(
					Legacy.NewPath,
					Some(Pin) if Pin == Derived.Path.as_str()
				);

				let Reason = if Allowed_By_Status {
					format!("status={}", Status.As_Str())
				} else if Pinned_To_Derived {
					match Legacy.NewPath {
						Some(Pin) => format!("pin={Pin}"),

						None => String::from("field-drift"),
					}
				} else if !Old_Path_Present {
					String::from("old-path-missing")
				} else {
					String::from("field-drift")
				};

				Report.Manifest_Documented.push(DocumentedRow {
					Key: Legacy.ID.to_string(),

					Reason: format!(
						"changed:{} ({})",
						Reason,
						Differences.join("; ")
					),
				});
			}
		} else {
			Report.Manifest_Only += 1;

			let Crate = Crate_Of(Legacy.ID);

			let Old_Key = format!("{}::{}", Crate, Old_Name(Legacy.ID));

			let Canonical_Key =
				format!("{}::{}", Crate, Legacy.CanonicalName);

			let Moved = Derived_By_Name
				.get(Old_Key.as_str())
				.copied()
				.or_else(|| Derived_By_Name.get(Canonical_Key.as_str()).copied());

			let Reason: Option<String> = if Allowed_By_Status {
				Some(format!("status={}", Status.As_Str()))
			} else if Pin_Resolved {
				Legacy.NewPath.map(|Pin| format!("pin={Pin}"))
			} else if !Old_Path_Present {
				Some(String::from("old-path-missing"))
			} else if !Is_Inventory_Language(Legacy.OldPath) {
				Some(String::from("outside-language-set"))
			} else if let Some(Path) = Moved {
				Some(format!("moved={Path}"))
			} else {
				None
			};

			match Reason {
				Some(Reason) => Report.Manifest_Documented.push(DocumentedRow {
					Key: Legacy.ID.to_string(),

					Reason,
				}),

				None => Report.Errors.push(format!(
					"migration-conversion-equality: manifest row `{}` has no derived declaration and is not documented (old path `{}` exists, status {}, declaration `{}`)",
					Legacy.ID,
					Legacy.OldPath,
					Status.As_Str(),
					Legacy.Declaration.As_Str()
				)),
			}
		}

		if let Some(Pin) = Legacy.NewPath {
			let Hit_By_ID = Found
				.map(|Derived| Derived.Path.as_str() == Pin)
				.unwrap_or(false);

			if !Pin_Resolved && !Hit_By_ID && !Allowed_By_Status {
				Report.NewPath_Unresolved.push(format!("{} -> {Pin}", Legacy.ID));

				Report.Errors.push(format!(
					"migration-conversion-equality: manifest row `{}` NewPath pin `{Pin}` does not resolve to a derived declaration",
					Legacy.ID
				));
			}
		}
	}

	Report.Derived_Only = Report.Derived_Declarations.saturating_sub(Found_By_ID);

	let mut Derived_Files: BBTreeMap<String, usize> = BBTreeMap::new();

	for (Index, File) in Snapshot.Files.iter().enumerate() {
		Derived_Files.insert(File.Path.clone(), Index);
	}

	for Legacy in Module_Rows {
		if Legacy.Classification != "NamespaceModule" {
			Report.Module_Classification_Variance += 1;

			Report.Errors.push(format!(
				"migration-conversion-equality: module row `{}` carries Classification `{}`; Modules rows are all derived `NamespaceModule`",
				Legacy.Path, Legacy.Classification
			));
		}

		if let Some(Pin) = Legacy.NewPath {
			Report.Module_NewPath_Variance += 1;

			Report.Errors.push(format!(
				"migration-conversion-equality: module row `{}` carries NewPath override `{Pin}`; Modules rows are all derived with no exceptions",
				Legacy.Path
			));
		}

		let Derived_File = Derived_Files
			.get(Legacy.Path)
			.map(|Index| &Snapshot.Files[*Index]);

		let Some(File) = Derived_File else {
			Report.Module_Only += 1;

			if Old_Path_Exists(Legacy.Path) {
				Report.Errors.push(format!(
					"migration-conversion-equality: module row `{}` exists on disk but is absent from the derived inventory",
					Legacy.Path
				));
			} else {
				Report.Module_Documented.push(DocumentedRow {
					Key: Legacy.Path.to_string(),

					Reason: String::from("old-path-missing"),
				});
			}

			continue;
		};

		let Prefix = match File.ModulePath.is_empty() {
			true => String::new(),

			false => format!("{}::", File.ModulePath),
		};

		let mut Derived_Inline: Vec<&str> = Snapshot
			.Modules
			.iter()
			.filter(|Each| Each.Path.as_str() == Legacy.Path && Each.Inline)
			.filter_map(|Each| Each.ModulePath.strip_prefix(Prefix.as_str()))
			.collect();

		Derived_Inline.sort();

		Derived_Inline.dedup();

		let mut Legacy_Inline: Vec<&str> = Legacy.Modules.to_vec();

		Legacy_Inline.sort();

		Legacy_Inline.dedup();

		let mut Reasons: Vec<String> = Vec::new();

		if File.Origin != Legacy.Origin {
			Reasons.push(format!(
				"origin-changed:{}->{}",
				Legacy.Origin.As_Str(),
				File.Origin.As_Str()
			));
		}

		if Derived_Inline != Legacy_Inline {
			Reasons.push(format!(
				"inline-modules-changed:[{}]->[{}]",
				Legacy_Inline.join(","),
				Derived_Inline.join(",")
			));
		}

		if Reasons.is_empty() {
			Report.Module_Equal += 1;
		} else {
			Report.Module_Changed += 1;

			Report.Module_Documented.push(DocumentedRow {
				Key: Legacy.Path.to_string(),

				Reason: Reasons.join("; "),
			});
		}
	}

	Report
}

/// Runs the Ontology Migration double-write conversion equality checkpoint.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let mut Out = Report::Report::New("migration-conversion-equality");

	let Root = Options.Root_Path();

	let Manifest_Rows: Vec<MigrationEntry::Struct> =
		Common::Notice::Migration::Manifest::Iter().copied().collect();

	let Curated_Rows: Vec<CuratedEntry::Struct> =
		Common::Notice::Migration::Manifest::Curated();

	let Module_Rows: Vec<ModuleFileRow::Struct> =
		Common::Notice::Migration::Modules::Iter().copied().collect();

	let Manifest_Shard_Rows: usize = Common::Notice::Migration::Manifest::SHARDS
		.iter()
		.map(|Each| Each.Len())
		.sum();

	let Module_Shard_Rows: usize = Common::Notice::Migration::Modules::SHARDS
		.iter()
		.map(|Each| Each.Len())
		.sum();

	let mut Seal_Failed = false;

	for Seal in SHARD_SEALS {
		let Sealed_Shard_Rows = match Seal.Kind {
			"Manifest" => Common::Notice::Migration::Manifest::SHARDS
				.iter()
				.find(|Each| Each.ID == Seal.Owner)
				.map(|Each| Each.Len()),

			"Modules" => Common::Notice::Migration::Modules::SHARDS
				.iter()
				.find(|Each| Each.ID == Seal.Owner)
				.map(|Each| Each.Len()),

			_ => None,
		};

		let Shard_Path = Root.join(Seal.Path);

		let Digest = Hosted::Scan::File::Digest(&Shard_Path);

		let Source = Hosted::Scan::File::Text(&Shard_Path);

		match (Digest, Source) {
			(Ok((Digest_Hex, Bytes)), Ok(Text)) => {
				let Source_Text: &str = Text.as_ref();

				let Lines = Source_Text.lines().count();

				if Digest_Hex == Seal.SHA256
					&& Bytes == Seal.Bytes
					&& Lines == Seal.Lines
					&& Sealed_Shard_Rows == Some(Seal.Rows)
				{
					Out.Pass(
						"shard-seal",

						&format!(
							"{} {}: sha256={Digest_Hex} bytes={Bytes} lines={Lines} rows={}",
							Seal.Kind, Seal.Owner, Seal.Rows
						),
					);
				} else {
					Seal_Failed = true;

					Out.Error(
						"shard-seal",

						&format!(
							"{} {}: sealed sha256={} bytes={} lines={} rows={} but read sha256={Digest_Hex} bytes={Bytes} lines={Lines} rows={Sealed_Shard_Rows:?}",
							Seal.Kind,
							Seal.Owner,
							Seal.SHA256,
							Seal.Bytes,
							Seal.Lines,
							Seal.Rows
						),
					);
				}
			},

			(Err(Why), _) | (_, Err(Why)) => {
				Seal_Failed = true;

				Out.Error(
					"shard-seal",

					&format!(
						"{} {}: {}: {Why}",
						Seal.Kind, Seal.Owner, Seal.Path
					),
				);
			},
		}
	}

	if Seal_Failed {
		Out.Error(
			"shard-seal",

			"pre-migration shard seals moved; re-seal the shards before comparing the derived inventory (migration batches change these seals)",
		);

		return Out;
	}

	if Manifest_Rows.len() != Manifest_Shard_Rows
		|| Module_Rows.len() != Module_Shard_Rows
	{
		Out.Error(
			"shard-count",

			&format!(
				"legacy iterators yield {} manifest rows and {} module rows, shards declare {} and {}",
				Manifest_Rows.len(),
				Module_Rows.len(),
				Manifest_Shard_Rows,
				Module_Shard_Rows
			),
		);

		return Out;
	}

	let Snapshot = match crate::Derivation::SourceInventory::Derive_Snapshot(
		&Root,
	) {
		Ok(Snapshot) => Snapshot,

		Err(Why) => {
			Out.Error("derived-inventory", &Why);

			return Out;
		},
	};

	let Exists = |Path: &str| Root.join(Path).is_file();

	let Equality = Compare(
		&Manifest_Rows,
		&Curated_Rows,
		&Module_Rows,
		&Snapshot,
		&Exists,
	);

	for Error in &Equality.Errors {
		Out.Error("equality", Error);
	}

	Out.Pass(
		"manifest-equality",

		&format!(
			"{} legacy manifest rows: {} equal, {} changed, {} manifest-only, {} documented, {} derived-only accepted",
			Equality.Manifest_Total,
			Equality.Manifest_Equal,
			Equality.Manifest_Changed,
			Equality.Manifest_Only,
			Equality.Manifest_Documented.len(),
			Equality.Derived_Only
		),
	);

	Out.Check(
		"curated-parity",

		Equality.NewPath_Parity
			&& Equality.Curated_Equal == Equality.Curated_Total
			&& Equality.NewPath_Unresolved.is_empty(),

		&format!(
			"{}/{} curated rows preserve the legacy decisions; {} NewPath override(s) [{}]; {} unresolved pin(s)",
			Equality.Curated_Equal,
			Equality.Curated_Total,
			Equality.Curated_Overrides.len(),
			Equality.Curated_Overrides.join(", "),
			Equality.NewPath_Unresolved.len()
		),
	);

	Out.Pass(
		"module-equality",

		&format!(
			"{} legacy module rows: {} equal, {} changed, {} module-only, {} documented; {} derived files, {} modules, {} declarations, {} tests",
			Equality.Module_Total,
			Equality.Module_Equal,
			Equality.Module_Changed,
			Equality.Module_Only,
			Equality.Module_Documented.len(),
			Equality.Derived_Files,
			Equality.Derived_Modules,
			Equality.Derived_Declarations,
			Equality.Derived_Tests
		),
	);

	for Row in &Equality.Manifest_Documented {
		Out.Info(
			"manifest-documented",
			&format!("{}: {}", Row.Key, Row.Reason),
		);
	}

	for Row in &Equality.Module_Documented {
		Out.Info(
			"module-documented",
			&format!("{}: {}", Row.Key, Row.Reason),
		);
	}

	if Out.Counts().Error == 0 {
		Out.Pass(
			"migration-conversion-equality",

			&format!(
				"{} manifest rows and {} module rows are equal or documented; curated NewPath overrides exact; {} derived declarations ({} derived-only) form the authoritative inventory",
				Equality.Manifest_Total,
				Equality.Module_Total,
				Equality.Derived_Declarations,
				Equality.Derived_Only
			),
		);
	}

	Out
}

#[cfg(test)]
mod Test {
	use super::*;

	use Common::Notice::Migration::Entry::{
		DeclarationKind,
		DeclarationOrigin,
		MigrationEntry,
	};

	use Common::Notice::Migration::Inventory::{
		DeclarationRow,
		FileRow,
		Language,
		ModuleRow,
		Snapshot,
	};

	use Common::Notice::Migration::Modules::ModuleFileRow;

	const Shared_Path: &str = "Element/Test/Source/Mod.rs";

	const Legacy_Path: &str = "Element/Test/Source/Legacy.js";

	const Moved_Path: &str = "Element/Test/Source/Moved/Alpha.rs";

	const Pin_Path: &str = "Element/Test/Source/Pin.rs";

	const Orphan_Path: &str = "Element/Test/Source/Orphan.rs";

	fn Legacy(
		ID: &'static str,

		CanonicalName: &'static str,

		OldPath: &'static str,

		NewPath: Option<&'static str>,

		Classification: &'static str,
	) -> MigrationEntry::Struct {
		MigrationEntry::Struct {
			ID,

			CanonicalName,

			OldPath,

			NewPath,

			Declaration: DeclarationKind::Enum::Struct,

			Origin: DeclarationOrigin::Enum::Authored,

			Classification,

			Dependencies: &[],

			Fields: &[],
		}
	}

	fn Module_Row(
		Path: &'static str,

		Modules: &'static [&'static str],
	) -> ModuleFileRow::Struct {
		ModuleFileRow::Struct {
			Path,

			Modules,

			Classification: "NamespaceModule",

			NewPath: None,

			Origin: DeclarationOrigin::Enum::Authored,
		}
	}

	fn File(
		Path: &str,

		ModulePath: &str,

		Origin: DeclarationOrigin::Enum,
	) -> FileRow::Struct {
		FileRow::Struct {
			Path: Path.to_string(),

			Crate: String::from("Test"),

			ModulePath: ModulePath.to_string(),

			Language: Language::Enum::Rust,

			Origin,

			Digest: "0".repeat(64),

			Bytes: 1,
		}
	}

	fn Declaration(
		TypeID: &str,

		Name: &str,

		Path: &str,

		Origin: DeclarationOrigin::Enum,
	) -> DeclarationRow::Struct {
		DeclarationRow::Struct {
			TypeID: TypeID.to_string(),

			Name: Name.to_string(),

			Crate: String::from("Test"),

			Module: String::from("Mod"),

			Path: Path.to_string(),

			Declaration: DeclarationKind::Enum::Struct,

			Origin,

			Language: Language::Enum::Rust,

			Digest: "0".repeat(64),

			Line: 1,
		}
	}

	fn Inline(Path: &str, ModulePath: &str, Name: &str) -> ModuleRow::Struct {
		ModuleRow::Struct {
			Path: Path.to_string(),

			ParentModule: String::from("Mod"),

			Name: Name.to_string(),

			ModulePath: ModulePath.to_string(),

			Inline: true,

			Target: None,

			Origin: DeclarationOrigin::Enum::Authored,

			Line: 1,
		}
	}

	fn Base() -> (
		Vec<MigrationEntry::Struct>,
		Vec<CuratedEntry::Struct>,
		Vec<ModuleFileRow::Struct>,
		Snapshot::Struct,
	) {
		let Manifest = vec![Legacy(
			"Test::Mod::Alpha",
			"Alpha",
			Shared_Path,
			None,
			"Reviewed_Unchanged_Container",
		)];

		let Curated = Manifest
			.iter()
			.map(CuratedEntry::Struct::From_Legacy)
			.collect();

		let Modules = vec![Module_Row(Shared_Path, &["Inner"])];

		let mut Snapshot = Snapshot::Struct::default();

		Snapshot
			.Files
			.push(File(Shared_Path, "Mod", DeclarationOrigin::Enum::Authored));

		Snapshot
			.Modules
			.push(Inline(Shared_Path, "Mod::Inner", "Inner"));

		Snapshot.Declarations.push(Declaration(
			"Test::Mod::Alpha",
			"Alpha",
			Shared_Path,
			DeclarationOrigin::Enum::Authored,
		));

		(Manifest, Curated, Modules, Snapshot)
	}

	#[test]
	fn NegativeControlRejectsUndocumentedManifestAndModuleDrift() {
		let Exists = |Path: &str| {
			Path == Shared_Path
				|| Path == Legacy_Path
				|| Path == Moved_Path
				|| Path == Orphan_Path
		};

		// Positive control: equal legacy rows and exact curated parity pass.
		let (Manifest, Curated, Modules, Snapshot) = Base();

		let Clean = Compare(&Manifest, &Curated, &Modules, &Snapshot, &Exists);

		assert!(Clean.Errors.is_empty(), "{:?}", Clean.Errors);

		assert_eq!(Clean.Manifest_Equal, 1);

		assert_eq!(Clean.Curated_Equal, 1);

		assert_eq!(Clean.Module_Equal, 1);

		assert!(Clean.NewPath_Parity);

		// 1. Field drift on an ID-resolved row is documented, not an error.
		let (Manifest, Curated, Modules, mut Snapshot) = Base();

		Snapshot.Declarations[0].Origin = DeclarationOrigin::Enum::Test;

		let Drifted = Compare(&Manifest, &Curated, &Modules, &Snapshot, &Exists);

		assert!(Drifted.Errors.is_empty(), "{:?}", Drifted.Errors);

		assert_eq!(Drifted.Manifest_Changed, 1);

		assert!(Drifted
			.Manifest_Documented
			.iter()
			.any(|Each| Each.Reason.contains("Origin")));

		// 1b. ID/name invariant break is an undocumented error.
		let (Manifest, Curated, Modules, mut Snapshot) = Base();

		Snapshot.Declarations[0].Name = String::from("Other");

		let Broken = Compare(&Manifest, &Curated, &Modules, &Snapshot, &Exists);

		assert_eq!(Broken.Manifest_Changed, 1);

		assert!(Broken
			.Errors
			.iter()
			.any(|Each| Each.contains("ID/name invariant")));

		// 2. Undocumented manifest-only row: old path exists, declaration gone, not Removed.
		let Manifest = vec![
			Legacy(
				"Test::Mod::Alpha",
				"Alpha",
				Shared_Path,
				None,
				"Reviewed_Unchanged_Container",
			),
			Legacy(
				"Test::Mod::Gone",
				"Gone",
				Shared_Path,
				None,
				"Reviewed_Unchanged_Container",
			),
		];

		let Curated = Manifest
			.iter()
			.map(CuratedEntry::Struct::From_Legacy)
			.collect::<Vec<_>>();

		let (_, _, Modules, Snapshot) = Base();

		let Only = Compare(&Manifest, &Curated, &Modules, &Snapshot, &Exists);

		assert!(Only
			.Errors
			.iter()
			.any(|Each| Each.contains("no derived declaration")));

		// 3. Documented manifest-only rows: Removed status, missing old path,
		// moved declaration and outside-language-set are accepted with reasons.
		let Manifest = vec![
			Legacy(
				"Test::Mod::Retired",
				"Retired",
				Shared_Path,
				None,
				"Removed_CarrierBody",
			),
			Legacy(
				"Test::Mod::Vanished",
				"Vanished",
				"Element/Test/Source/Deleted.rs",
				None,
				"Reviewed_Unchanged_Container",
			),
			Legacy(
				"Test::Mod::Beta",
				"Beta",
				Shared_Path,
				None,
				"Reviewed_Unchanged_Container",
			),
			Legacy(
				"Test::Mod::Legacy",
				"Legacy",
				Legacy_Path,
				None,
				"Reviewed_Unchanged_Container",
			),
		];

		let Curated = Manifest
			.iter()
			.map(CuratedEntry::Struct::From_Legacy)
			.collect::<Vec<_>>();

		let (_, _, Modules, mut Snapshot) = Base();

		Snapshot
			.Files
			.push(File(Moved_Path, "Mod::Moved", DeclarationOrigin::Enum::Authored));

		Snapshot.Declarations.push(Declaration(
			"Test::Mod::Moved::Beta",
			"Beta",
			Moved_Path,
			DeclarationOrigin::Enum::Authored,
		));

		let Documented = Compare(&Manifest, &Curated, &Modules, &Snapshot, &Exists);

		assert!(Documented.Errors.is_empty(), "{:?}", Documented.Errors);

		assert_eq!(Documented.Manifest_Only, 4);

		assert_eq!(Documented.Manifest_Documented.len(), 4);

		assert!(Documented
			.Manifest_Documented
			.iter()
			.any(|Each| Each.Reason == "status=Removed"));

		assert!(Documented
			.Manifest_Documented
			.iter()
			.any(|Each| Each.Reason == "old-path-missing"));

		assert!(Documented
			.Manifest_Documented
			.iter()
			.any(|Each| Each.Reason == format!("moved={Moved_Path}")));

		assert!(Documented
			.Manifest_Documented
			.iter()
			.any(|Each| Each.Reason == "outside-language-set"));

		// 4. Module Classification and NewPath variance fail closed.
		let (Manifest, Curated, _, Snapshot) = Base();

		let Bad_Modules = vec![ModuleFileRow::Struct {
			Path: Shared_Path,

			Modules: &["Inner"],

			Classification: "Custom",

			NewPath: Some(Pin_Path),

			Origin: DeclarationOrigin::Enum::Authored,
		}];

		let Variance = Compare(&Manifest, &Curated, &Bad_Modules, &Snapshot, &Exists);

		assert_eq!(Variance.Module_Classification_Variance, 1);

		assert_eq!(Variance.Module_NewPath_Variance, 1);

		assert_eq!(Variance.Errors.len(), 2);

		// 5. Module row absent from derived files while its path exists fails closed.
		let (Manifest, Curated, _, Snapshot) = Base();

		let Orphan_Modules = vec![Module_Row(Orphan_Path, &[])];

		let Orphan = Compare(&Manifest, &Curated, &Orphan_Modules, &Snapshot, &Exists);

		assert!(Orphan
			.Errors
			.iter()
			.any(|Each| Each.contains("absent from the derived inventory")));

		// 6. Module origin and inline drift is documented, never silent.
		let (Manifest, Curated, Modules, mut Snapshot) = Base();

		Snapshot.Files[0].Origin = DeclarationOrigin::Enum::Test;

		Snapshot.Modules[0].Inline = false;

		Snapshot.Modules[0].Target = Some(String::from(Shared_Path));

		let Drift = Compare(&Manifest, &Curated, &Modules, &Snapshot, &Exists);

		assert!(Drift.Errors.is_empty(), "{:?}", Drift.Errors);

		assert_eq!(Drift.Module_Changed, 1);

		assert!(Drift
			.Module_Documented
			.iter()
			.any(|Each| Each.Reason.contains("origin-changed")));

		assert!(Drift
			.Module_Documented
			.iter()
			.any(|Each| Each.Reason.contains("inline-modules-changed")));

		// 7. Curated NewPath parity and unresolved pins fail closed.
		let (Manifest, _, Modules, Snapshot) = Base();

		let mut Curated = Manifest
			.iter()
			.map(CuratedEntry::Struct::From_Legacy)
			.collect::<Vec<_>>();

		Curated[0].NewPath = Some(Pin_Path);

		let Pin_Drift = Compare(&Manifest, &Curated, &Modules, &Snapshot, &Exists);

		assert!(!Pin_Drift.NewPath_Parity);

		assert!(Pin_Drift
			.Errors
			.iter()
			.any(|Each| Each.contains("NewPath overrides")));

		let Manifest = vec![Legacy(
			"Test::Mod::Alpha",
			"Alpha",
			Shared_Path,
			Some(Pin_Path),
			"Reviewed_Unchanged_Container",
		)];

		let Curated = Manifest
			.iter()
			.map(CuratedEntry::Struct::From_Legacy)
			.collect::<Vec<_>>();

		let Pinned = Compare(&Manifest, &Curated, &Modules, &Snapshot, &Exists);

		assert_eq!(Pinned.NewPath_Unresolved.len(), 1);

		assert!(Pinned
			.Errors
			.iter()
			.any(|Each| Each.contains("NewPath pin")));
	}
}

use bbtree::unsync::BBTreeMap;

use ::ValidateModel::{Options, Report};

use Common::Notice::Migration::{
	Classification,
	CuratedEntry,
	Entry::MigrationEntry,
	Modules::ModuleFileRow,
	Status::MigrationStatus,
};

use Common::Notice::Migration::Inventory::Snapshot;
