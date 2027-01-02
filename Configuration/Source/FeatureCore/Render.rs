//! # FeatureCore::Render: deterministic Rust and TypeScript projections
//!
//! ## Contract
//!
//! - `Render_Rust`: the generated runtime table
//!   (`Element/Mountain/Configuration/Generated/FeatureCore/Manifest.rs`):
//!   `SCHEMA`, `SnapshotFeature`, `FeatureDef`, `CapabilityDef`,
//!   `ProfileSnapshot`, `PROFILES`, `FEATURES`, `CAPABILITIES`, `Compiled`,
//!   `Profile`, `Current` plus the typed `Runtime` module (compile-time feature
//!   constants and capability queries for profile/kind/flavor/build).
//!   `FEATURES` carries every registry row once, including the shared
//!   implementation and availability of the feature's active path; `PROFILES[]`
//!   carries only compact `Enabled`/`Inactive` indices into `FEATURES` (with a
//!   generation-time round-trip check), and the emitted `Features(Profile)` /
//!   `Defines(Profile)` resolvers expand them without duplicating per-profile
//!   rows or build-time defines. The Rust tables are packed into one private
//!   `STRINGS` pool with `u16` columns, deduped shared slice tables for
//!   profiles/flavors, capability values, capability pairs, enabled/inactive
//!   index lists and Cargo feature lists, and const builders that reconstruct
//!   the public `FEATURES`/`CAPABILITIES`/`PROFILES` slices; sorted index
//!   tables back binary-search `Profile`/`Feature`/`Capability` lookups.
//! - `Render_Capability_TS`: the compact Common TypeScript capability/tier
//!   vocabulary
//!   (`Element/Common/TypeScript/Generated/FeatureCore/Capability.ts`):
//!   capability names, domains, defaults, allowed values and pure capability
//!   queries, consumed directly by constant-only consumers such as Wind's Tauri
//!   main-process tier modules.
//! - `Render_Runtime_TS`: the one Common TypeScript runtime capability API
//!   (`Element/Common/TypeScript/Generated/FeatureCore/Runtime.ts`), consumed
//!   through `@codeeditorland/common/Generated/FeatureCore/Runtime.js`; it
//!   re-exports `Capability.ts` so existing imports keep working without
//!   duplicating the capability vocabulary. The exported profile maps derive
//!   from one compact `ProfileRows` table backed by shared string, kind, Cargo
//!   feature, capability and feature-set tables by index, so each profile name
//!   and shared value is emitted once.
//! - `Render_TS`: the Sky defines compatibility projection
//!   (`Element/Sky/Source/Generated/FeatureCore/Defines.ts`), a re-export of
//!   the Common runtime capability API (no second per-profile table).
//! - `Stamp` / `Certificate_JSON`: canonical `Land.Certificate/1` provenance
//!   (generator, regen, policy, input digests, output digests, invariants, gaps
//!   as findings, metadata) so the engine certificate and the committed
//!   artifact are one document.
//!
//! ## Limits
//!
//! - Text only; writes nothing. The engine writes artifacts.

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::FeatureCore::Model::{
	Core,
	FeatureDef,
	FeatureRow,
	FeatureSnapshot,
	Policy,
};

use super::{Contract, Resolve};

/// Digest of the core with `Digest` cleared (compact JSON, SHA-256).
///
/// # Errors
///
/// Returns a message when the core cannot be serialised.
pub fn Digest_Of(Core: &Core) -> Result<String, String> {
	let mut Copy = Core.clone();

	Copy.Digest.clear();

	let Text = serde_json::to_string(&Copy)
		.map_err(|Cause| format!("feature core digest: {Cause}"))?;

	Ok(Hosted::Digest::Bytes::Fn(Text.as_bytes()))
}

/// A Rust string literal for deterministic generated text.
fn R(Text: &str) -> String {
	serde_json::to_string(Text).unwrap_or_else(|_| String::from("\"\""))
}

/// The `ReactorFeature` / `NonReactorFeature` Cargo-feature selectors of one
/// registry row.
fn Selectors(Row: &FeatureRow) -> (&'static str, &'static str) {
	if Resolve::Is_Reactor_Feature(Row) { (Row.ID, "") } else { ("", Row.ID) }
}

/// A Rust expression for one implementation string: the shared defaults
/// reference the generated constants so each long literal appears once.
fn Implementation_Expression(Text: &str) -> String {
	if Text == ::FeatureCore::Model::Shim_Non_Reactor {
		String::from("SHIM_NON_REACTOR")
	} else if Text == ::FeatureCore::Model::Shim_Reactor {
		String::from("SHIM_REACTOR")
	} else if Text == ::FeatureCore::Model::Host_Non_Reactor {
		String::from("HOST_NON_REACTOR")
	} else if Text == ::FeatureCore::Model::Host_Reactor {
		String::from("HOST_REACTOR")
	} else {
		R(Text)
	}
}

/// Shared string pool for the compact generated Rust row tables.
struct String_Pool {
	Entries: Vec<String>,

	Index: BBTreeMap<String, u16>,
}

impl String_Pool {
	fn New() -> Self {
		String_Pool { Entries: Vec::new(), Index: BBTreeMap::new() }
	}

	fn Intern(&mut self, Value: &str) -> u16 {
		if let Some(Index) = self.Index.get(Value) {
			return *Index;
		}

		let Index = self.Entries.len();

		if Index > u16::MAX as usize {
			panic!("FeatureCore string pool exceeds u16 column indices");
		}

		self.Entries.push(Implementation_Expression(Value));

		self.Index.insert(Value.to_string(), Index as u16);

		Index as u16
	}

	fn Text(&self) -> String {
		let mut Out = String::from(
			"/// Shared string pool for the compact generated row tables.\nconst STRINGS:&[&'static str] = &[\n",
		);

		for Each in &self.Entries {
			let _ = writeln!(Out, "\t{Each},");
		}

		Out.push_str("];\n\n");

		Out
	}
}

/// Intern one `&'static [&'static str]` list and return its `u16` index.
fn Unique_Strings(Table: &mut Vec<Vec<String>>, Values: &[String]) -> u16 {
	if let Some(Index) = Table.iter().position(|Each| Each.as_slice() == Values)
	{
		return Index as u16;
	}

	let Index = Table.len();

	if Index > u16::MAX as usize {
		panic!("FeatureCore string list table exceeds u16 column indices");
	}

	Table.push(Values.to_vec());

	Index as u16
}

/// Intern one `&'static [u8]` list and return its `u16` index.
fn Unique_Bytes(Table: &mut Vec<Vec<u8>>, Values: &[u8]) -> u16 {
	if let Some(Index) = Table.iter().position(|Each| Each.as_slice() == Values)
	{
		return Index as u16;
	}

	let Index = Table.len();

	if Index > u16::MAX as usize {
		panic!("FeatureCore byte list table exceeds u16 column indices");
	}

	Table.push(Values.to_vec());

	Index as u16
}

/// Intern one capability pair list and return its `u16` index.
fn Unique_Pairs(
	Table: &mut Vec<Vec<(String, String)>>,

	Values: &BBTreeMap<String, String>,
) -> u16 {
	let Row: Vec<(String, String)> = Values
		.iter()
		.map(|(Key, Value)| (Key.clone(), Value.clone()))
		.collect();

	if let Some(Index) =
		Table.iter().position(|Each| Each.as_slice() == Row.as_slice())
	{
		return Index as u16;
	}

	let Index = Table.len();

	if Index > u16::MAX as usize {
		panic!("FeatureCore pair list table exceeds u16 column indices");
	}

	Table.push(Row);

	Index as u16
}

/// Emit one packed `u16` column constant.
fn Column(Name: &str, Values: &[u16]) -> String {
	let mut Out = format!("const {Name}:&[u16] = &[\n");

	for Chunk in Values.chunks(32) {
		let Line: Vec<String> =
			Chunk.iter().map(|Each| Each.to_string()).collect();

		let _ = writeln!(Out, "\t{},", Line.join(", "));
	}

	Out.push_str("];\n\n");

	Out
}

/// Emit one shared `&'static [&'static str]` list table.
fn String_Lists(Name: &str, Table: &[Vec<String>]) -> String {
	let mut Out = format!("const {Name}:&[&'static [&'static str]] = &[\n");

	for Row in Table {
		let Items: Vec<String> = Row.iter().map(|Each| R(Each)).collect();

		let _ = writeln!(Out, "\t&[{}],", Items.join(", "));
	}

	Out.push_str("];\n\n");

	Out
}

/// Emit one shared `&'static [u8]` list table.
fn Byte_Lists(Name: &str, Table: &[Vec<u8>]) -> String {
	let mut Out = format!("const {Name}:&[&'static [u8]] = &[\n");

	for Row in Table {
		let Items: Vec<String> =
			Row.iter().map(|Each| Each.to_string()).collect();

		let _ = writeln!(Out, "\t&[{}],", Items.join(", "));
	}

	Out.push_str("];\n\n");

	Out
}

/// Emit one shared capability pair list table.
fn Pair_Lists(Name: &str, Table: &[Vec<(String, String)>]) -> String {
	let mut Out = format!(
		"const {Name}:&[&'static [(&'static str, &'static str)]] = &[\n"
	);

	for Row in Table {
		let Items: Vec<String> = Row
			.iter()
			.map(|(Key, Value)| format!("({}, {})", R(Key), R(Value)))
			.collect();

		let _ = writeln!(Out, "\t&[{}],", Items.join(", "));
	}

	Out.push_str("];\n\n");

	Out
}

/// The shared active-path implementation and availability of one registry row.
fn Runtime_Fields(Owner: &str, ID: &str) -> (&'static str, &'static str) {
	match Registry_Row(Owner, ID) {
		Some(Row) => {
			(
				Resolve::Implementation_Of(Row),
				Resolve::Availability_Of(Row).Key(),
			)
		},

		None => ("", ""),
	}
}

/// The compact `(Enabled, Inactive)` feature-index lists of one profile
/// snapshot. Generation-time round-trip: every enabled resolved row must equal
/// the row the generated `Features(Profile)` resolver reconstructs from
/// `FeatureDef`, so the compact representation cannot change runtime behavior.
pub(super) fn Compact_Profile(
	Core: &Core,

	Snapshot: &FeatureSnapshot,

	Index_Of: &BBTreeMap<String, u8>,
) -> (Vec<u8>, Vec<u8>) {
	let mut Enabled: Vec<u8> = Vec::new();

	let mut Inactive: Vec<u8> = Vec::new();

	for Feature in Snapshot.Features.iter().filter(|Each| Each.Enabled) {
		let Key = format!("{}::{}", Feature.Owner, Feature.ID);

		let Index = match Index_Of.get(&Key) {
			Some(Index) => *Index,

			None => {
				panic!(
					"feature `{}` ({}) enabled in profile `{}` is not in the feature registry",
					Feature.ID, Feature.Owner, Snapshot.Profile
				)
			},
		};

		let Def = match Core.Features.get(Index as usize) {
			Some(Def) => Def,

			None => {
				panic!(
					"feature `{}` ({}) index {Index} is outside the feature registry",
					Feature.ID, Feature.Owner
				)
			},
		};

		let Inactive_Flag = Feature.Availability
			== ::FeatureCore::Model::Availability::Unavailable;

		let (Implementation, Availability) =
			Runtime_Fields(&Def.Owner, &Def.ID);

		let Expected_Availability = match Inactive_Flag {
			true => "Unavailable",

			false => Availability,
		};

		let Expected_Reason = match Inactive_Flag {
			true => {
				"enabled under FeatureCore; route branch inactive for this profile flavor"
			},

			false => "enabled",
		};

		if Feature.ID != Def.ID
			|| Feature.Owner != Def.Owner
			|| Feature.Strategy.Key() != Def.Strategy.Key()
			|| Feature.Availability.Key() != Expected_Availability
			|| Feature.Implementation != Implementation
			|| Feature.Reason != Expected_Reason
		{
			panic!(
				"profile `{}` feature `{}` ({}) does not round-trip through the compact FeatureDef row",
				Snapshot.Profile, Feature.ID, Feature.Owner
			);
		}

		Enabled.push(Index);

		if Inactive_Flag {
			Inactive.push(Index);
		}
	}

	(Enabled, Inactive)
}

/// Render the generated runtime Rust table.
pub fn Render_Rust(Core: &Core) -> String {
	let mut Pool = String_Pool::New();

	let mut Feature_ID: Vec<u16> = Vec::new();

	let mut Feature_Owner: Vec<u16> = Vec::new();

	let mut Feature_Domain: Vec<u16> = Vec::new();

	let mut Feature_Strategy: Vec<u16> = Vec::new();

	let mut Feature_Reactor_Feature: Vec<u16> = Vec::new();

	let mut Feature_Non_Reactor_Feature: Vec<u16> = Vec::new();

	let mut Feature_Implementation: Vec<u16> = Vec::new();

	let mut Feature_Availability: Vec<u16> = Vec::new();

	let mut Feature_Profiles_Column: Vec<u16> = Vec::new();

	let mut Feature_Flavors_Column: Vec<u16> = Vec::new();

	let mut Feature_Summary: Vec<u16> = Vec::new();

	let mut Feature_Profiles: Vec<Vec<String>> = Vec::new();

	let mut Feature_Flavors: Vec<Vec<String>> = Vec::new();

	for Def in &Core.Features {
		let Row = Registry_Row(&Def.Owner, &Def.ID);

		let (Reactor_Feature, Non_Reactor_Feature) = match Row {
			Some(Row) => Selectors(Row),

			None => ("", ""),
		};

		let (Implementation, Availability) = match Row {
			Some(Row) => {
				(
					Resolve::Implementation_Of(Row),
					Resolve::Availability_Of(Row).Key(),
				)
			},

			None => ("", ""),
		};

		Feature_ID.push(Pool.Intern(&Def.ID));

		Feature_Owner.push(Pool.Intern(&Def.Owner));

		Feature_Domain.push(Pool.Intern(&Def.Domain));

		Feature_Strategy.push(Pool.Intern(Def.Strategy.Key()));

		Feature_Reactor_Feature.push(Pool.Intern(Reactor_Feature));

		Feature_Non_Reactor_Feature.push(Pool.Intern(Non_Reactor_Feature));

		Feature_Implementation.push(Pool.Intern(Implementation));

		Feature_Availability.push(Pool.Intern(Availability));

		Feature_Profiles_Column
			.push(Unique_Strings(&mut Feature_Profiles, &Def.Profiles));

		Feature_Flavors_Column
			.push(Unique_Strings(&mut Feature_Flavors, &Def.Flavors));

		Feature_Summary.push(Pool.Intern(&Def.Summary));
	}

	let mut Capability_ID: Vec<u16> = Vec::new();

	let mut Capability_Name: Vec<u16> = Vec::new();

	let mut Capability_Domain: Vec<u16> = Vec::new();

	let mut Capability_Default: Vec<u16> = Vec::new();

	let mut Capability_Strategy: Vec<u16> = Vec::new();

	let mut Capability_Values_Column: Vec<u16> = Vec::new();

	let mut Capability_Values: Vec<Vec<String>> = Vec::new();

	for Def in &Core.Capabilities {
		Capability_ID.push(Pool.Intern(&Def.ID));

		Capability_Name.push(Pool.Intern(&Def.Name));

		Capability_Domain.push(Pool.Intern(&Def.Domain));

		Capability_Default.push(Pool.Intern(&Def.Default));

		Capability_Values_Column
			.push(Unique_Strings(&mut Capability_Values, &Def.Values));

		Capability_Strategy.push(Pool.Intern(Def.Strategy.Key()));
	}

	let mut Index_Of: BBTreeMap<String, u8> = BBTreeMap::new();

	for (Index, Def) in Core.Features.iter().enumerate() {
		if Index > u8::MAX as usize {
			panic!(
				"feature `{}` ({}) index {Index} exceeds the compact u8 feature-index range",
				Def.ID, Def.Owner
			);
		}

		Index_Of.insert(format!("{}::{}", Def.Owner, Def.ID), Index as u8);
	}

	let mut Profile_Name: Vec<u16> = Vec::new();

	let mut Profile_Base: Vec<u16> = Vec::new();

	let mut Profile_Flavor: Vec<u16> = Vec::new();

	let mut Profile_Shell: Vec<u16> = Vec::new();

	let mut Profile_Workbench: Vec<u16> = Vec::new();

	let mut Profile_Extension_Host: Vec<u16> = Vec::new();

	let mut Profile_Transport: Vec<u16> = Vec::new();

	let mut Profile_Cargo_Profile: Vec<u16> = Vec::new();

	let mut Profile_Reactor: Vec<bool> = Vec::new();

	let mut Profile_Enabled_Column: Vec<u16> = Vec::new();

	let mut Profile_Inactive_Column: Vec<u16> = Vec::new();

	let mut Profile_Capabilities_Column: Vec<u16> = Vec::new();

	let mut Profile_Cargo_Features_Column: Vec<u16> = Vec::new();

	let mut Profile_Enabled: Vec<Vec<u8>> = Vec::new();

	let mut Profile_Inactive: Vec<Vec<u8>> = Vec::new();

	let mut Profile_Capabilities: Vec<Vec<(String, String)>> = Vec::new();

	let mut Profile_Cargo_Features: Vec<Vec<String>> = Vec::new();

	for Snapshot in &Core.Profiles {
		Profile_Name.push(Pool.Intern(&Snapshot.Profile));

		Profile_Base.push(Pool.Intern(&Snapshot.Base));

		Profile_Flavor.push(Pool.Intern(&Snapshot.Flavor));

		Profile_Shell.push(Pool.Intern(&Snapshot.Shell));

		Profile_Workbench.push(Pool.Intern(&Snapshot.Workbench));

		Profile_Extension_Host.push(Pool.Intern(&Snapshot.ExtensionHost));

		Profile_Transport.push(Pool.Intern(&Snapshot.Transport));

		Profile_Reactor.push(Snapshot.Reactor);

		Profile_Cargo_Profile.push(Pool.Intern(&Snapshot.CargoProfile));

		let (Enabled, Inactive) = Compact_Profile(Core, Snapshot, &Index_Of);

		Profile_Enabled_Column
			.push(Unique_Bytes(&mut Profile_Enabled, &Enabled));

		Profile_Inactive_Column
			.push(Unique_Bytes(&mut Profile_Inactive, &Inactive));

		Profile_Capabilities_Column.push(Unique_Pairs(
			&mut Profile_Capabilities,
			&Snapshot.Capabilities,
		));

		Profile_Cargo_Features_Column.push(Unique_Strings(
			&mut Profile_Cargo_Features,
			&Snapshot.CargoFeatures,
		));
	}

	let Feature_Count = Core.Features.len();

	let Capability_Count = Core.Capabilities.len();

	let Profile_Count = Core.Profiles.len();

	let mut Feature_Order: Vec<usize> = (0..Feature_Count).collect();

	Feature_Order.sort_by(|Left, Right| {
		Core.Features[*Left]
			.ID
			.cmp(&Core.Features[*Right].ID)
			.then_with(|| Left.cmp(Right))
	});

	let Feature_Index: Vec<u16> =
		Feature_Order.iter().map(|Each| *Each as u16).collect();

	let mut Capability_Order: Vec<usize> = (0..Capability_Count).collect();

	Capability_Order.sort_by(|Left, Right| {
		Core.Capabilities[*Left]
			.Name
			.cmp(&Core.Capabilities[*Right].Name)
			.then_with(|| Left.cmp(Right))
	});

	let Capability_Index: Vec<u16> =
		Capability_Order.iter().map(|Each| *Each as u16).collect();

	let mut Profile_Order: Vec<usize> = (0..Profile_Count).collect();

	Profile_Order.sort_by(|Left, Right| {
		Core.Profiles[*Left]
			.Profile
			.cmp(&Core.Profiles[*Right].Profile)
			.then_with(|| Left.cmp(Right))
	});

	let Profile_Index: Vec<u16> =
		Profile_Order.iter().map(|Each| *Each as u16).collect();

	let mut Tables = String::new();

	Tables.push_str(&Pool.Text());

	Tables.push_str("/// Read one pooled string by row and packed column.\nconst fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	for (Name, Values) in [
		("FEATURE_ID", &Feature_ID),
		("FEATURE_OWNER", &Feature_Owner),
		("FEATURE_DOMAIN", &Feature_Domain),
		("FEATURE_STRATEGY", &Feature_Strategy),
		("FEATURE_REACTOR_FEATURE", &Feature_Reactor_Feature),
		("FEATURE_NON_REACTOR_FEATURE", &Feature_Non_Reactor_Feature),
		("FEATURE_IMPLEMENTATION", &Feature_Implementation),
		("FEATURE_AVAILABILITY", &Feature_Availability),
		("FEATURE_PROFILES_COLUMN", &Feature_Profiles_Column),
		("FEATURE_FLAVORS_COLUMN", &Feature_Flavors_Column),
		("FEATURE_SUMMARY", &Feature_Summary),
		("CAPABILITY_ID", &Capability_ID),
		("CAPABILITY_NAME", &Capability_Name),
		("CAPABILITY_DOMAIN", &Capability_Domain),
		("CAPABILITY_DEFAULT", &Capability_Default),
		("CAPABILITY_VALUES_COLUMN", &Capability_Values_Column),
		("CAPABILITY_STRATEGY", &Capability_Strategy),
		("PROFILE_NAME", &Profile_Name),
		("PROFILE_BASE", &Profile_Base),
		("PROFILE_FLAVOR", &Profile_Flavor),
		("PROFILE_SHELL", &Profile_Shell),
		("PROFILE_WORKBENCH", &Profile_Workbench),
		("PROFILE_EXTENSION_HOST", &Profile_Extension_Host),
		("PROFILE_TRANSPORT", &Profile_Transport),
		("PROFILE_CARGO_PROFILE", &Profile_Cargo_Profile),
		("PROFILE_ENABLED_COLUMN", &Profile_Enabled_Column),
		("PROFILE_INACTIVE_COLUMN", &Profile_Inactive_Column),
		("PROFILE_CAPABILITIES_COLUMN", &Profile_Capabilities_Column),
		("PROFILE_CARGO_FEATURES_COLUMN", &Profile_Cargo_Features_Column),
		("FEATURE_INDEX", &Feature_Index),
		("CAPABILITY_INDEX", &Capability_Index),
		("PROFILE_INDEX", &Profile_Index),
	] {
		Tables.push_str(&Column(Name, Values));
	}

	Tables.push_str(&String_Lists("FEATURE_PROFILES", &Feature_Profiles));

	Tables.push_str(&String_Lists("FEATURE_FLAVORS", &Feature_Flavors));

	Tables.push_str(&String_Lists("CAPABILITY_VALUES", &Capability_Values));

	Tables.push_str(&Byte_Lists("PROFILE_ENABLED", &Profile_Enabled));

	Tables.push_str(&Byte_Lists("PROFILE_INACTIVE", &Profile_Inactive));

	Tables.push_str(&Pair_Lists("PROFILE_CAPABILITIES", &Profile_Capabilities));

	Tables.push_str(&String_Lists(
		"PROFILE_CARGO_FEATURES",
		&Profile_Cargo_Features,
	));

	Tables.push_str("const PROFILE_REACTOR:&[bool] = &[\n");

	for Chunk in Profile_Reactor.chunks(32) {
		let Line: Vec<String> =
			Chunk.iter().map(|Each| Each.to_string()).collect();

		let _ = writeln!(Tables, "\t{},", Line.join(", "));
	}

	Tables.push_str("];\n\n");

	let _ = write!(
		Tables,
		"const fn Build_Features() -> [FeatureDef; {Feature_Count}] {{\n\tlet mut Rows:[FeatureDef; {Feature_Count}] = [FeatureDef {{\n\t\tID:\"\",\n\t\tOwner:\"\",\n\t\tDomain:\"\",\n\t\tStrategy:\"\",\n\t\tReactorFeature:\"\",\n\t\tNonReactorFeature:\"\",\n\t\tImplementation:\"\",\n\t\tAvailability:\"\",\n\t\tProfiles:&[],\n\t\tFlavors:&[],\n\t\tSummary:\"\",\n\t}}; {Feature_Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Feature_Count} {{\n\t\tRows[Index] = FeatureDef {{\n\t\t\tID:Text(STRINGS, FEATURE_ID, Index),\n\t\t\tOwner:Text(STRINGS, FEATURE_OWNER, Index),\n\t\t\tDomain:Text(STRINGS, FEATURE_DOMAIN, Index),\n\t\t\tStrategy:Text(STRINGS, FEATURE_STRATEGY, Index),\n\t\t\tReactorFeature:Text(STRINGS, FEATURE_REACTOR_FEATURE, Index),\n\t\t\tNonReactorFeature:Text(STRINGS, FEATURE_NON_REACTOR_FEATURE, Index),\n\t\t\tImplementation:Text(STRINGS, FEATURE_IMPLEMENTATION, Index),\n\t\t\tAvailability:Text(STRINGS, FEATURE_AVAILABILITY, Index),\n\t\t\tProfiles:FEATURE_PROFILES[FEATURE_PROFILES_COLUMN[Index] as usize],\n\t\t\tFlavors:FEATURE_FLAVORS[FEATURE_FLAVORS_COLUMN[Index] as usize],\n\t\t\tSummary:Text(STRINGS, FEATURE_SUMMARY, Index),\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n"
	);

	Tables.push_str("/// Every generated feature definition, in registry order.\npub const FEATURES:&[FeatureDef] = &Build_Features();\n\n");

	let _ = write!(
		Tables,
		"const fn Build_Capabilities() -> [CapabilityDef; {Capability_Count}] {{\n\tlet mut Rows:[CapabilityDef; {Capability_Count}] = [CapabilityDef {{\n\t\tID:\"\",\n\t\tName:\"\",\n\t\tDomain:\"\",\n\t\tDefault:\"\",\n\t\tValues:&[],\n\t\tStrategy:\"\",\n\t}}; {Capability_Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Capability_Count} {{\n\t\tRows[Index] = CapabilityDef {{\n\t\t\tID:Text(STRINGS, CAPABILITY_ID, Index),\n\t\t\tName:Text(STRINGS, CAPABILITY_NAME, Index),\n\t\t\tDomain:Text(STRINGS, CAPABILITY_DOMAIN, Index),\n\t\t\tDefault:Text(STRINGS, CAPABILITY_DEFAULT, Index),\n\t\t\tValues:CAPABILITY_VALUES[CAPABILITY_VALUES_COLUMN[Index] as usize],\n\t\t\tStrategy:Text(STRINGS, CAPABILITY_STRATEGY, Index),\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n"
	);

	Tables.push_str("/// Every generated capability definition, in registry order.\npub const CAPABILITIES:&[CapabilityDef] = &Build_Capabilities();\n\n");

	let _ = write!(
		Tables,
		"const fn Build_Profiles() -> [ProfileSnapshot; {Profile_Count}] {{\n\tlet mut Rows:[ProfileSnapshot; {Profile_Count}] = [ProfileSnapshot {{\n\t\tName:\"\",\n\t\tBase:\"\",\n\t\tFlavor:\"\",\n\t\tShell:\"\",\n\t\tWorkbench:\"\",\n\t\tExtensionHost:\"\",\n\t\tTransport:\"\",\n\t\tReactor:false,\n\t\tCargoProfile:\"\",\n\t\tEnabled:&[],\n\t\tInactive:&[],\n\t\tCapabilities:&[],\n\t\tCargoFeatures:&[],\n\t}}; {Profile_Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Profile_Count} {{\n\t\tRows[Index] = ProfileSnapshot {{\n\t\t\tName:Text(STRINGS, PROFILE_NAME, Index),\n\t\t\tBase:Text(STRINGS, PROFILE_BASE, Index),\n\t\t\tFlavor:Text(STRINGS, PROFILE_FLAVOR, Index),\n\t\t\tShell:Text(STRINGS, PROFILE_SHELL, Index),\n\t\t\tWorkbench:Text(STRINGS, PROFILE_WORKBENCH, Index),\n\t\t\tExtensionHost:Text(STRINGS, PROFILE_EXTENSION_HOST, Index),\n\t\t\tTransport:Text(STRINGS, PROFILE_TRANSPORT, Index),\n\t\t\tReactor:PROFILE_REACTOR[Index],\n\t\t\tCargoProfile:Text(STRINGS, PROFILE_CARGO_PROFILE, Index),\n\t\t\tEnabled:PROFILE_ENABLED[PROFILE_ENABLED_COLUMN[Index] as usize],\n\t\t\tInactive:PROFILE_INACTIVE[PROFILE_INACTIVE_COLUMN[Index] as usize],\n\t\t\tCapabilities:PROFILE_CAPABILITIES[PROFILE_CAPABILITIES_COLUMN[Index] as usize],\n\t\t\tCargoFeatures:PROFILE_CARGO_FEATURES[PROFILE_CARGO_FEATURES_COLUMN[Index] as usize],\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n"
	);

	Tables.push_str("/// Every generated profile snapshot, in registry order.\npub const PROFILES:&[ProfileSnapshot] = &Build_Profiles();");

	let mut Report_Order = String::new();

	for Name in ::FeatureCore::Registry::Report::Order::Const {
		let _ = write!(Report_Order, "\t{},\n", R(Name));
	}

	let Schema_Text = Core.Schema.as_str();

	let Schema = R(&Core.Schema);

	let Profile_Count = Core.Profiles.len().to_string();

	let Feature_Count = Core.Features.len().to_string();

	let Capability_Count = Core.Capabilities.len().to_string();

	let Runtime = Runtime_Rust(Core);

	let Implementations = format!(
		"pub const SHIM_NON_REACTOR:&str = {};\npub const SHIM_REACTOR:&str = {};\npub const HOST_NON_REACTOR:&str = {};\npub const HOST_REACTOR:&str = {};\n",
		R(::FeatureCore::Model::Shim_Non_Reactor),
		R(::FeatureCore::Model::Shim_Reactor),
		R(::FeatureCore::Model::Host_Non_Reactor),
		R(::FeatureCore::Model::Host_Reactor),
	);

	::Generator::Render::Template::Fill(
		include_str!("Render/Rust.template"),
		&[
			("CLASSIFICATION", ::FeatureCore::Model::Runtime_Classification),
			("SCHEMA_TEXT", Schema_Text),
			("SCHEMA", Schema.as_str()),
			("PROFILE_COUNT", Profile_Count.as_str()),
			("FEATURE_COUNT", Feature_Count.as_str()),
			("CAPABILITY_COUNT", Capability_Count.as_str()),
			("IMPLEMENTATIONS", Implementations.as_str()),
			("TABLES", Tables.as_str()),
			("RUNTIME", Runtime.as_str()),
			("REPORT_ORDER", Report_Order.as_str()),
		],
	)
}

/// Look up the registry row of one feature by its unique `(Owner, ID)` key.
fn Registry_Row(Owner: &str, ID: &str) -> Option<&'static FeatureRow> {
	::FeatureCore::Registry::Feature::Find_Of::Fn(Owner, ID)
}

/// A deterministic Rust identifier for a registry feature ID.
fn Ident(Text: &str) -> String {
	let mut Out = String::with_capacity(Text.len() + 1);

	for (Index, Character) in Text.chars().enumerate() {
		if Character.is_ascii_alphanumeric() || Character == '_' {
			if Index == 0 && Character.is_ascii_digit() {
				Out.push('_');
			}

			Out.push(Character);
		} else {
			Out.push('_');
		}
	}

	if Out.is_empty() {
		Out.push_str("Feature");
	}

	if {
		let Eliminated: &[&str] = &[
			"as", "async", "await", "break", "const", "continue", "crate",
			"dyn", "else", "enum", "extern", "false", "fn", "for", "if",
			"impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
			"ref", "return", "self", "Self", "static", "struct", "super",
			"trait", "true", "type", "unsafe", "use", "where", "while",
		];

		Eliminated
	}
	.contains(&Out.as_str())
	{
		Out.push('_');
	}

	Out
}

/// Distinct strings in sorted order.
fn Unique_Sorted(Values: impl Iterator<Item = String>) -> Vec<String> {
	let mut Out: Vec<String> = Values.collect();

	Out.sort();

	Out.dedup();

	Out
}

/// A comma-separated list of Rust string literals.
fn Quoted(Values: &[String]) -> String {
	let mut Out = String::new();

	for (Index, Each) in Values.iter().enumerate() {
		if Index > 0 {
			Out.push_str(", ");
		}

		Out.push_str(&R(Each));
	}

	Out
}

/// Render the typed runtime capability API module embedded in the Rust
/// projection: compile-time feature constants plus profile/kind/flavor/build
/// and capability queries.
fn Runtime_Rust(Core: &Core) -> String {
	let Mountain: Vec<&::FeatureCore::Model::FeatureDef> =
		Core.Features.iter().filter(|Each| Each.Owner == "Mountain").collect();

	let mut Out = String::new();

	Out.push_str(
		"/// Typed runtime capability API projected from the canonical FeatureCore graph.\n",
	);

	Out.push_str("pub mod Runtime {\n");

	Out.push_str("\t/// Compile-time feature constants: one `const` per Mountain-owned registry feature.\n");

	Out.push_str("\tpub mod Feature {\n");

	for Def in &Mountain {
		let Name = Ident(&Def.ID);

		let _ = write!(
			Out,
			"\t\t/// Compile-time constant for registry feature `{}`.\n\t\tpub const {Name}:bool = cfg!(feature = {});\n",
			Def.ID,
			R(&Def.ID)
		);
	}

	Out.push_str("\n\t\t/// Every Mountain-owned feature in registry order with its compiled state.\n");

	Out.push_str("\t\tpub const ALL:&[(&str, bool)] = &[\n");

	for Def in &Mountain {
		let Name = Ident(&Def.ID);

		let _ = write!(Out, "\t\t\t({}, {Name}),\n", R(&Def.ID));
	}

	Out.push_str("\t\t];\n\n");

	Out.push_str("\t\t/// Whether one Mountain-owned registry feature is compiled into this build; unknown or non-Mountain names return `false`.\n");

	Out.push_str("\t\tpub fn Compiled(ID:&str) -> bool {\n\t\t\tmatch ID {\n");

	for Def in &Mountain {
		let Name = Ident(&Def.ID);

		let _ = write!(Out, "\t\t\t\t{} => {Name},\n", R(&Def.ID));
	}

	Out.push_str("\t\t\t\t_ => false,\n\t\t\t}\n\t\t}\n");

	Out.push_str("\t}\n\n");

	Out.push_str(
		"\t/// Capability queries over the canonical capability registry.\n",
	);

	Out.push_str("\tpub mod Capability {\n");

	Out.push_str("\t\t/// Declared capability names in registry order.\n\t\tpub const NAMES:&[&str] = &[");

	for (Index, Each) in Core.Capabilities.iter().enumerate() {
		if Index > 0 {
			Out.push_str(", ");
		}

		Out.push_str(&R(&Each.Name));
	}

	Out.push_str("];\n\n");

	Out.push_str("\t\t/// Look up a declared capability row; unknown capability names return `None`.\n");

	Out.push_str("\t\tpub fn Find(Name:&str) -> Option<&'static super::super::CapabilityDef> {\n\t\t\tsuper::super::CAPABILITIES.iter().find(|Each| Each.Name == Name)\n\t\t}\n\n");

	Out.push_str("\t\t/// Whether `Name` is a declared capability.\n\t\tpub fn Known(Name:&str) -> bool { Find(Name).is_some() }\n\n");

	Out.push_str("\t\t/// Default value of a declared capability; unknown capability names return `None`.\n\t\tpub fn Default(Name:&str) -> Option<&'static str> {\n\t\t\tFind(Name).map(|Each| Each.Default)\n\t\t}\n\n");

	Out.push_str("\t\t/// Allowed values of a declared capability; unknown capability names return `None`.\n\t\tpub fn Values(Name:&str) -> Option<&'static [&'static str]> {\n\t\t\tFind(Name).map(|Each| Each.Values)\n\t\t}\n\n");

	Out.push_str("\t\t/// Whether `Value` is allowed for the declared capability `Name`; unknown capabilities accept nothing.\n\t\tpub fn Accepts(Name:&str, Value:&str) -> bool {\n\t\t\tmatch Find(Name) {\n\t\t\t\tSome(Each) => Each.Values.iter().any(|Allowed| *Allowed == Value),\n\t\t\t\tNone => false,\n\t\t\t}\n\t\t}\n\n");

	Out.push_str("\t\t/// Resolved capability value for one profile snapshot; unknown capability names return `None`.\n\t\tpub fn Value(Profile:&super::super::ProfileSnapshot, Name:&str) -> Option<&'static str> {\n\t\t\tlet Row = Find(Name)?;\n\t\t\tSome(Profile.Capabilities.iter().find(|(Key, _)| *Key == Row.Name).map(|(_, Value)| *Value).unwrap_or(Row.Default))\n\t\t}\n\n");

	Out.push_str("\t\t/// Resolved capability value for the running build: the runtime `Tier<Name>` environment override first, then the selected profile snapshot, then the registry default. Unknown capability names return `None`.\n");

	Out.push_str("\t\tpub fn Resolve(Name:&str) -> Option<String> {\n\t\t\tlet Row = Find(Name)?;\n\t\t\tlet Key = format!(\"Tier{}\", Row.Name);\n\t\t\tif let Some(Value) = Hosted::Environment::Read::String(&Key) {\n\t\t\t\tif !Value.is_empty() {\n\t\t\t\t\treturn Some(Value);\n\t\t\t\t}\n\t\t\t}\n\t\t\tif let Some(Selected) = super::Profile::Selected() {\n\t\t\t\tif let Some(Found) = Value(Selected.Profile, Name) {\n\t\t\t\t\treturn Some(Found.to_string());\n\t\t\t\t}\n\t\t\t}\n\t\t\tSome(Row.Default.to_string())\n\t\t}\n\n");

	Out.push_str("\t\t/// Whether the running build resolves the declared capability `Name` to `Value`; unknown capabilities return `false`.\n\t\tpub fn Is(Name:&str, Value:&str) -> bool {\n\t\t\tResolve(Name).as_deref() == Some(Value)\n\t\t}\n");

	Out.push_str("\t}\n\n");

	Out.push_str("\t/// Profile queries: environment override first, then the compiled-feature match.\n");

	Out.push_str("\tpub mod Profile {\n");

	Out.push_str("\t\t/// One selected generated profile snapshot and how it was selected.\n\t\t#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n\t\tpub struct Selection {\n\t\t\tpub Profile:&'static super::super::ProfileSnapshot,\n\t\t\tpub Source:&'static str,\n\t\t\tpub Ambiguous:bool,\n\t\t}\n\n");

	Out.push_str("\t\t/// Every generated profile name in snapshot order.\n\t\tpub const NAMES:&[&str] = &[");

	for (Index, Each) in Core.Profiles.iter().enumerate() {
		if Index > 0 {
			Out.push_str(", ");
		}

		Out.push_str(&R(&Each.Profile));
	}

	Out.push_str("];\n\n");

	Out.push_str("\t\t/// The environment-selected profile (`LAND_PROFILE`, `LandProfile`, `Profile`), if any.\n\t\tpub fn Current() -> Option<&'static super::super::ProfileSnapshot> {\n\t\t\tsuper::super::Current()\n\t\t}\n\n");

	Out.push_str("\t\t/// Look up a generated profile snapshot by name or base name.\n\t\tpub fn Named(Name:&str) -> Option<&'static super::super::ProfileSnapshot> {\n\t\t\tsuper::super::Profile(Name)\n\t\t}\n\n");

	Out.push_str("\t\t/// Select the generated profile for the running build: the environment selector first, then the compiled-feature match through the shared pure `SelectProfile` scorer with the optional product-flavor hint.\n");

	Out.push_str("\t\tpub fn Select(Flavor:Option<&str>) -> Option<Selection> {\n\t\t\tif let Some(Found) = super::super::Current() {\n\t\t\t\treturn Some(Selection { Profile:Found, Source:\"environment\", Ambiguous:false });\n\t\t\t}\n\t\t\tlet Candidates:Vec<Common::Domain::FeatureAvailability::SelectProfile::Candidate<'static>> = super::super::PROFILES.iter().map(|Each| Common::Domain::FeatureAvailability::SelectProfile::Candidate { Name:Each.Name, Flavor:Each.Flavor, CargoFeatures:Each.CargoFeatures }).collect();\n\t\t\tlet Compiled = |Name:&str| super::Feature::Compiled(Name);\n\t\t\tmatch Common::Domain::FeatureAvailability::SelectProfile::Fn(&Candidates, &Compiled, Flavor) {\n\t\t\t\tSome(Found) => super::super::PROFILES.get(Found.Index).map(|Each| Selection { Profile:Each, Source:\"compiled-features\", Ambiguous:Found.Ambiguous }),\n\t\t\t\tNone => None,\n\t\t\t}\n\t\t}\n\n");

	Out.push_str("\t\t/// Select the generated profile for the running build using the `ProductFlavor` environment override as the tie-breaking flavor hint.\n\t\tpub fn Selected() -> Option<Selection> {\n\t\t\tlet Flavor = Hosted::Environment::Read::String(\"ProductFlavor\");\n\t\t\tSelect(Flavor.as_deref())\n\t\t}\n\n");

	Out.push_str("\t\t/// Base profile name of one snapshot.\n\t\tpub fn Base(Profile:&super::super::ProfileSnapshot) -> &'static str { Profile.Base }\n\n");

	Out.push_str("\t\t/// Product flavor of one snapshot.\n\t\tpub fn Flavor(Profile:&super::super::ProfileSnapshot) -> &'static str { Profile.Flavor }\n\n");

	Out.push_str("\t\t/// Whether one snapshot is a `-reactor` profile.\n\t\tpub fn Reactor(Profile:&super::super::ProfileSnapshot) -> bool { Profile.Reactor }\n\n");

	Out.push_str("\t\t/// Cargo profile of one snapshot (`dev` or `release`).\n\t\tpub fn CargoProfile(Profile:&super::super::ProfileSnapshot) -> &'static str { Profile.CargoProfile }\n\n");

	Out.push_str("\t\t/// Whether one snapshot enables the registry feature `ID`.\n\t\tpub fn Has_Feature(Profile:&super::super::ProfileSnapshot, ID:&str) -> bool {\n\t\t\tProfile.Enabled.iter().any(|Index| super::super::FEATURES.get(*Index as usize).map(|Each| Each.ID == ID).unwrap_or(false))\n\t\t}\n\n");

	Out.push_str("\t\t/// Capability value of one snapshot; unknown capability names return `None`.\n\t\tpub fn Capability(Profile:&super::super::ProfileSnapshot, Name:&str) -> Option<&'static str> {\n\t\t\tsuper::Capability::Value(Profile, Name)\n\t\t}\n");

	Out.push_str("\t}\n\n");

	let Shells =
		Unique_Sorted(Core.Profiles.iter().map(|Each| Each.Shell.clone()));

	let Workbenches =
		Unique_Sorted(Core.Profiles.iter().map(|Each| Each.Workbench.clone()));

	let Extension_Hosts = Unique_Sorted(
		Core.Profiles.iter().map(|Each| Each.ExtensionHost.clone()),
	);

	let Transports =
		Unique_Sorted(Core.Profiles.iter().map(|Each| Each.Transport.clone()));

	let Flavors =
		Unique_Sorted(Core.Profiles.iter().map(|Each| Each.Flavor.clone()));

	Out.push_str("\t/// Kind queries over the canonical shell/workbench/extension-host/transport vocabulary.\n");

	Out.push_str("\tpub mod Kind {\n");

	Out.push_str("\t\t/// Typed shell/workbench/extension-host/transport kind of one profile snapshot.\n\t\t#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n\t\tpub struct Kind {\n\t\t\tpub Shell:&'static str,\n\t\t\tpub Workbench:&'static str,\n\t\t\tpub ExtensionHost:&'static str,\n\t\t\tpub Transport:&'static str,\n\t\t}\n\n");

	let _ = write!(
		Out,
		"\t\t/// Shell kinds present in the generated snapshots.\n\t\tpub const SHELLS:&[&str] = &[{}];\n\n",
		Quoted(&Shells)
	);

	let _ = write!(
		Out,
		"\t\t/// Workbench kinds present in the generated snapshots.\n\t\tpub const WORKBENCHES:&[&str] = &[{}];\n\n",
		Quoted(&Workbenches)
	);

	let _ = write!(
		Out,
		"\t\t/// Extension-host kinds present in the generated snapshots.\n\t\tpub const EXTENSION_HOSTS:&[&str] = &[{}];\n\n",
		Quoted(&Extension_Hosts)
	);

	let _ = write!(
		Out,
		"\t\t/// Transport kinds present in the generated snapshots.\n\t\tpub const TRANSPORTS:&[&str] = &[{}];\n\n",
		Quoted(&Transports)
	);

	Out.push_str("\t\t/// The kind of one profile snapshot.\n\t\tpub fn Of(Profile:&super::super::ProfileSnapshot) -> Kind {\n\t\t\tKind { Shell:Profile.Shell, Workbench:Profile.Workbench, ExtensionHost:Profile.ExtensionHost, Transport:Profile.Transport }\n\t\t}\n\n");

	Out.push_str("\t\tpub fn Known_Shell(Value:&str) -> bool { SHELLS.iter().any(|Each| *Each == Value) }\n\n");

	Out.push_str("\t\tpub fn Known_Workbench(Value:&str) -> bool { WORKBENCHES.iter().any(|Each| *Each == Value) }\n\n");

	Out.push_str("\t\tpub fn Known_ExtensionHost(Value:&str) -> bool { EXTENSION_HOSTS.iter().any(|Each| *Each == Value) }\n\n");

	Out.push_str("\t\tpub fn Known_Transport(Value:&str) -> bool { TRANSPORTS.iter().any(|Each| *Each == Value) }\n");

	Out.push_str("\t}\n\n");

	Out.push_str(
		"\t/// Flavor queries over the canonical product-flavor vocabulary.\n",
	);

	Out.push_str("\tpub mod Flavor {\n");

	let _ = write!(
		Out,
		"\t\t/// Distinct product flavors present in the generated snapshots.\n\t\tpub const ALL:&[&str] = &[{}];\n\n",
		Quoted(&Flavors)
	);

	Out.push_str("\t\t/// Product flavor of one snapshot.\n\t\tpub fn Of(Profile:&super::super::ProfileSnapshot) -> &'static str { Profile.Flavor }\n\n");

	Out.push_str("\t\t/// Whether `Value` is a flavor present in the generated snapshots.\n\t\tpub fn Known(Value:&str) -> bool { ALL.iter().any(|Each| *Each == Value) }\n\n");

	Out.push_str("\t\t/// The running build's product flavor: the `ProductFlavor` environment override, else the selected profile's flavor.\n\t\tpub fn Current() -> Option<String> {\n\t\t\tmatch Hosted::Environment::Read::String(\"ProductFlavor\") {\n\t\t\t\tSome(Value) if !Value.is_empty() => Some(Value),\n\t\t\t\t_ => super::Profile::Selected().map(|Each| Each.Profile.Flavor.to_string()),\n\t\t\t}\n\t\t}\n");

	Out.push_str("\t}\n\n");

	Out.push_str("\t/// Build queries over one profile snapshot's Cargo profile, reactor flag and resolved feature list.\n");

	Out.push_str("\tpub mod Build {\n");

	Out.push_str("\t\t/// Typed Cargo profile, reactor flag and resolved feature list of one profile snapshot.\n\t\t#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n\t\tpub struct Build {\n\t\t\tpub CargoProfile:&'static str,\n\t\t\tpub Reactor:bool,\n\t\t\tpub CargoFeatures:&'static [&'static str],\n\t\t}\n\n");

	Out.push_str("\t\t/// The build facts of one profile snapshot.\n\t\tpub fn Of(Profile:&super::super::ProfileSnapshot) -> Build {\n\t\t\tBuild { CargoProfile:Profile.CargoProfile, Reactor:Profile.Reactor, CargoFeatures:Profile.CargoFeatures }\n\t\t}\n\n");

	Out.push_str("\t\t/// Whether the running binary compiled the Mountain registry feature `ID`.\n\t\tpub fn Compiled(ID:&str) -> bool { super::Feature::Compiled(ID) }\n\n");

	Out.push_str("\t\t/// Whether the running binary compiled the `ReactorBackend` umbrella.\n\t\tpub fn Reactor_Compiled() -> bool { super::Feature::Compiled(\"ReactorBackend\") }\n\n");

	Out.push_str("\t\t/// Whether one snapshot enables the registry feature `ID`.\n\t\tpub fn Has_Feature(Profile:&super::super::ProfileSnapshot, ID:&str) -> bool { super::Profile::Has_Feature(Profile, ID) }\n");

	Out.push_str("\t}\n");

	Out.push_str("}\n");

	Out
}

/// Render the compact Common TypeScript capability/tier vocabulary module:
/// capability names, domains, defaults, allowed values and pure capability
/// queries. `Runtime.ts` re-exports it so existing imports keep working, and
/// constant-only consumers (Wind's Tauri main-process tier modules) import it
/// directly without evaluating the full profile/feature tables.
pub fn Render_Capability_TS(Core: &Core) -> String {
	let mut Capability_Object = String::new();

	for (Index, Each) in Core.Capabilities.iter().enumerate() {
		if Index > 0 {
			Capability_Object.push_str(",\n");
		}

		let _ = write!(Capability_Object, "\t{}: {}", Each.Name, R(&Each.Name));
	}

	let mut Capability_Domain_Names: Vec<String> = Vec::new();

	let mut Capability_Domain_Index: BBTreeMap<String, usize> =
		BBTreeMap::new();

	let mut Capability_Domain_Indices: Vec<usize> = Vec::new();

	for Each in &Core.Capabilities {
		let Position = match Capability_Domain_Index.get(&Each.Domain) {
			Some(Found) => *Found,

			None => {
				let Position = Capability_Domain_Names.len();

				Capability_Domain_Names.push(Each.Domain.clone());

				Capability_Domain_Index.insert(Each.Domain.clone(), Position);

				Position
			},
		};

		Capability_Domain_Indices.push(Position);
	}

	let mut Capability_Domain_Name_Text = String::new();

	for (Index, Each) in Capability_Domain_Names.iter().enumerate() {
		if Index > 0 {
			Capability_Domain_Name_Text.push_str(", ");
		}

		Capability_Domain_Name_Text.push_str(&R(Each));
	}

	let mut Capability_Domain_Index_Text = String::new();

	for (Index, Each) in Capability_Domain_Indices.iter().enumerate() {
		if Index > 0 {
			Capability_Domain_Index_Text.push_str(", ");
		}

		let _ = write!(Capability_Domain_Index_Text, "{Each}");
	}

	let mut Capability_Default_Indices: Vec<usize> = Vec::new();

	for Each in &Core.Capabilities {
		let Position = match Each
			.Values
			.iter()
			.position(|Allowed| Allowed == &Each.Default)
		{
			Some(Position) => Position,

			None => {
				panic!(
					"capability `{}` default `{}` is not an allowed value",
					Each.Name, Each.Default
				)
			},
		};

		Capability_Default_Indices.push(Position);
	}

	let mut Capability_Default_Index_Text = String::new();

	for (Index, Each) in Capability_Default_Indices.iter().enumerate() {
		if Index > 0 {
			Capability_Default_Index_Text.push_str(", ");
		}

		let _ = write!(Capability_Default_Index_Text, "{Each}");
	}

	let mut Capability_Value_Rows = String::new();

	for (Index, Each) in Core.Capabilities.iter().enumerate() {
		if Index > 0 {
			Capability_Value_Rows.push_str(", ");
		}

		Capability_Value_Rows.push('[');

		for (Value_Index, Value) in Each.Values.iter().enumerate() {
			if Value_Index > 0 {
				Capability_Value_Rows.push_str(", ");
			}

			Capability_Value_Rows.push_str(&R(Value));
		}

		Capability_Value_Rows.push(']');
	}

	let Schema_Text = Core.Schema.as_str();

	let Schema = R(&Core.Schema);

	::Generator::Render::Template::Fill(
		include_str!("Render/TypeScriptCapability.template"),
		&[
			("CLASSIFICATION", ::FeatureCore::Model::Runtime_Classification),
			("SCHEMA_TEXT", Schema_Text),
			("SCHEMA", Schema.as_str()),
			("CAPABILITY_NAME_OBJECT", Capability_Object.as_str()),
			("CAPABILITY_DOMAIN_NAMES", Capability_Domain_Name_Text.as_str()),
			(
				"CAPABILITY_DOMAIN_INDICES",
				Capability_Domain_Index_Text.as_str(),
			),
			(
				"CAPABILITY_DEFAULT_INDICES",
				Capability_Default_Index_Text.as_str(),
			),
			("CAPABILITY_VALUE_ROWS", Capability_Value_Rows.as_str()),
		],
	)
}

/// Intern one shared profile string into the generated profile string pool.
fn Intern_String(
	Pool: &mut Vec<String>,

	Index: &mut BBTreeMap<String, usize>,

	Value: &str,
) -> usize {
	if let Some(Found) = Index.get(Value) {
		return *Found;
	}

	let Position = Pool.len();

	Pool.push(Value.to_string());

	Index.insert(Value.to_string(), Position);

	Position
}

/// Registry feature index of one profile feature identifier.
fn Feature_Index_Of(
	Index: &BBTreeMap<String, usize>,

	Profile: &str,

	ID: &str,
) -> usize {
	match Index.get(ID) {
		Some(Found) => *Found,

		None => {
			panic!(
				"profile `{Profile}` references feature `{ID}` missing from the feature registry"
			)
		},
	}
}

/// Render the Common TypeScript runtime capability API.
///
/// The exported profile maps derive in the template from one compact
/// `ProfileRows` table: each row names a profile once and references the shared
/// string, kind, Cargo feature, capability and feature-set tables by index.
pub fn Render_Runtime_TS(Core: &Core) -> String {
	let mut Feature_IDs: Vec<String> = Vec::new();

	for Each in &Core.Features {
		if !Feature_IDs.contains(&Each.ID) {
			Feature_IDs.push(Each.ID.clone());
		}
	}

	let mut Feature_Name_Rows = String::new();

	for Each in &Feature_IDs {
		let _ = write!(Feature_Name_Rows, "\t{},\n", R(Each));
	}

	let mut Feature_ID_Index: BBTreeMap<String, usize> = BBTreeMap::new();

	for (Index, Each) in Feature_IDs.iter().enumerate() {
		Feature_ID_Index.insert(Each.clone(), Index);
	}

	let mut Cargo_Feature_Values: Vec<Vec<usize>> = Vec::new();

	let mut Cargo_Feature_Index: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Capability_Values: Vec<Vec<(String, String)>> = Vec::new();

	let mut Capability_Index: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Feature_Values: Vec<Vec<usize>> = Vec::new();

	let mut Feature_Set_Index: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Kind_Values: Vec<(String, String, String, String)> = Vec::new();

	let mut Kind_Index: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Strings: Vec<String> = Vec::new();

	let mut String_Index: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Profile_Rows = String::new();

	let mut Profile_Name_Entries = String::new();

	let mut Name_Rule = true;

	for Snapshot in &Core.Profiles {
		let Expected = if Snapshot.Reactor {
			format!("{}-reactor", Snapshot.Base)
		} else {
			Snapshot.Base.clone()
		};

		if Snapshot.Profile != Expected {
			Name_Rule = false;

			break;
		}
	}

	for Snapshot in &Core.Profiles {
		let Cargo_Features: Vec<usize> = Snapshot
			.CargoFeatures
			.iter()
			.map(|Each| {
				Feature_Index_Of(&Feature_ID_Index, &Snapshot.Profile, Each)
			})
			.collect();

		let Cargo_Feature_Key = Cargo_Features
			.iter()
			.map(|Each| Each.to_string())
			.collect::<Vec<String>>()
			.join("\u{1}");

		let Cargo_Feature_Ref =
			match Cargo_Feature_Index.get(&Cargo_Feature_Key) {
				Some(Index) => *Index,

				None => {
					let Index = Cargo_Feature_Values.len();

					Cargo_Feature_Values.push(Cargo_Features);

					Cargo_Feature_Index.insert(Cargo_Feature_Key, Index);

					Index
				},
			};

		let Capability_Rows: Vec<(String, String)> = Snapshot
			.Capabilities
			.iter()
			.map(|(Key, Value)| (Key.clone(), Value.clone()))
			.collect();

		let Capability_Key = Capability_Rows
			.iter()
			.map(|(Key, Value)| format!("{Key}={Value}"))
			.collect::<Vec<String>>()
			.join("\u{1}");

		let Capability_Ref = match Capability_Index.get(&Capability_Key) {
			Some(Index) => *Index,

			None => {
				let Index = Capability_Values.len();

				Capability_Values.push(Capability_Rows);

				Capability_Index.insert(Capability_Key, Index);

				Index
			},
		};

		let Enabled: Vec<usize> = Snapshot
			.Features
			.iter()
			.filter(|Each| Each.Enabled)
			.map(|Each| {
				Feature_Index_Of(&Feature_ID_Index, &Snapshot.Profile, &Each.ID)
			})
			.collect();

		let Enabled_Key = Enabled
			.iter()
			.map(|Each| Each.to_string())
			.collect::<Vec<String>>()
			.join("\u{1}");

		let Enabled_Ref = match Feature_Set_Index.get(&Enabled_Key) {
			Some(Index) => *Index,

			None => {
				let Index = Feature_Values.len();

				Feature_Values.push(Enabled);

				Feature_Set_Index.insert(Enabled_Key, Index);

				Index
			},
		};

		let Kind_Key = format!(
			"{}\u{1}{}\u{1}{}\u{1}{}",
			Snapshot.Shell,
			Snapshot.Workbench,
			Snapshot.ExtensionHost,
			Snapshot.Transport
		);

		let Kind_Ref = match Kind_Index.get(&Kind_Key) {
			Some(Index) => *Index,

			None => {
				let Index = Kind_Values.len();

				Kind_Values.push((
					Snapshot.Shell.clone(),
					Snapshot.Workbench.clone(),
					Snapshot.ExtensionHost.clone(),
					Snapshot.Transport.clone(),
				));

				Kind_Index.insert(Kind_Key, Index);

				Index
			},
		};

		let Base_Ref =
			Intern_String(&mut Strings, &mut String_Index, &Snapshot.Base);

		let Flavor_Ref =
			Intern_String(&mut Strings, &mut String_Index, &Snapshot.Flavor);

		let Cargo_Profile_Ref = Intern_String(
			&mut Strings,
			&mut String_Index,
			&Snapshot.CargoProfile,
		);

		let _ = write!(Profile_Name_Entries, "\t{},\n", R(&Snapshot.Profile));

		let _ = write!(
			Profile_Rows,
			"\t[{}, {}, {}, {}, {}, {}, {}, {}],\n",
			Base_Ref,
			Flavor_Ref,
			u8::from(Snapshot.Reactor),
			Kind_Ref,
			Cargo_Profile_Ref,
			Cargo_Feature_Ref,
			Capability_Ref,
			Enabled_Ref,
		);
	}

	let Profile_Name_Rows = if Name_Rule {
		String::new()
	} else {
		format!(
			"const ProfileNameRows: readonly string[] = [\n{}];\n\n",
			Profile_Name_Entries
		)
	};

	let mut Profile_Kind_Rows = String::new();

	for (Shell, Workbench, Extension_Host, Transport) in &Kind_Values {
		let Shell_Ref = Intern_String(&mut Strings, &mut String_Index, Shell);

		let Workbench_Ref =
			Intern_String(&mut Strings, &mut String_Index, Workbench);

		let Extension_Host_Ref =
			Intern_String(&mut Strings, &mut String_Index, Extension_Host);

		let Transport_Ref =
			Intern_String(&mut Strings, &mut String_Index, Transport);

		let _ = write!(
			Profile_Kind_Rows,
			"\t[{}, {}, {}, {}],\n",
			Shell_Ref, Workbench_Ref, Extension_Host_Ref, Transport_Ref
		);
	}

	let mut Cargo_Feature_Rows = String::new();

	for Values in &Cargo_Feature_Values {
		Cargo_Feature_Rows.push_str("\t[");

		for (Value_Index, Each) in Values.iter().enumerate() {
			if Value_Index > 0 {
				Cargo_Feature_Rows.push_str(", ");
			}

			let _ = write!(Cargo_Feature_Rows, "{Each}");
		}

		Cargo_Feature_Rows.push_str("],\n");
	}

	let mut Profile_Capability_Rows = String::new();

	for Values in &Capability_Values {
		Profile_Capability_Rows.push_str("\t[");

		for (Index, Capability) in Core.Capabilities.iter().enumerate() {
			if Index > 0 {
				Profile_Capability_Rows.push_str(", ");
			}

			let Value =
				match Values.iter().find(|(Key, _)| Key == &Capability.Name) {
					Some((_, Value)) => Value.as_str(),

					None => {
						panic!(
							"profile capability set is missing capability `{}`",
							Capability.Name
						)
					},
				};

			let Value_Index = match Capability
				.Values
				.iter()
				.position(|Allowed| Allowed.as_str() == Value)
			{
				Some(Position) => Position,

				None => {
					panic!(
						"profile capability `{}` value `{}` is not allowed by the registry",
						Capability.Name, Value
					)
				},
			};

			let _ = write!(Profile_Capability_Rows, "{Value_Index}");
		}

		Profile_Capability_Rows.push_str("],\n");
	}

	let mut Capability_Order: Vec<usize> =
		(0..Core.Capabilities.len()).collect();

	Capability_Order.sort_by(|Left, Right| {
		Core.Capabilities[*Left].Name.cmp(&Core.Capabilities[*Right].Name)
	});

	let mut Capability_Order_Text = String::new();

	for (Index, Each) in Capability_Order.iter().enumerate() {
		if Index > 0 {
			Capability_Order_Text.push_str(", ");
		}

		let _ = write!(Capability_Order_Text, "{Each}");
	}

	let mut Profile_Feature_Rows = String::new();

	for Values in &Feature_Values {
		Profile_Feature_Rows.push_str("\t[");

		for (Value_Index, Each) in Values.iter().enumerate() {
			if Value_Index > 0 {
				Profile_Feature_Rows.push_str(", ");
			}

			let _ = write!(Profile_Feature_Rows, "{Each}");
		}

		Profile_Feature_Rows.push_str("],\n");
	}

	let mut Separator: Option<&str> = None;

	for Candidate in ["|", "~", "^", ";", ":", ","] {
		if Strings.iter().all(|Each| !Each.contains(Candidate)) {
			Separator = Some(Candidate);

			break;
		}
	}

	let Profile_Strings = match Separator {
		Some(Used) if !Strings.is_empty() => {
			format!("{}.split({})", R(&Strings.join(Used)), R(Used))
		},

		_ => {
			let mut Out = String::from("[\n");

			for Each in &Strings {
				let _ = write!(Out, "\t{},\n", R(Each));
			}

			Out.push(']');

			Out
		},
	};

	let Name_Helper = if Name_Rule {
		"const ProfileNameOf = (Row: (typeof ProfileRows)[number], _Index: number): string => ProfileStrings[Row[0]]! + (Row[2] === 1 ? \"-reactor\" : \"\");\n\n"
	} else {
		"const ProfileNameOf = (_Row: (typeof ProfileRows)[number], Index: number): string => ProfileNameRows[Index]!;\n\n"
	};

	let Name_Expression = "ProfileNameOf(Row, Index)";

	let Schema_Text = Core.Schema.as_str();

	let Schema = R(&Core.Schema);

	let Version = R(Contract::Version);

	let Profile_Count = Core.Profiles.len().to_string();

	let Feature_Count = Core.Features.len().to_string();

	let Capability_Count = Core.Capabilities.len().to_string();

	::Generator::Render::Template::Fill(
		include_str!("Render/TypeScriptRuntime.template"),
		&[
			("CLASSIFICATION", ::FeatureCore::Model::Runtime_Classification),
			("SCHEMA_TEXT", Schema_Text),
			("SCHEMA", Schema.as_str()),
			("VERSION", Version.as_str()),
			("PROFILE_COUNT", Profile_Count.as_str()),
			("FEATURE_COUNT", Feature_Count.as_str()),
			("CAPABILITY_COUNT", Capability_Count.as_str()),
			("FEATURE_NAME_ROWS", Feature_Name_Rows.as_str()),
			("PROFILE_STRINGS", Profile_Strings.as_str()),
			("PROFILE_KIND_ROWS", Profile_Kind_Rows.as_str()),
			("CARGO_FEATURE_ROWS", Cargo_Feature_Rows.as_str()),
			("PROFILE_CAPABILITY_ROWS", Profile_Capability_Rows.as_str()),
			("CAPABILITY_ORDER", Capability_Order_Text.as_str()),
			("PROFILE_FEATURE_ROWS", Profile_Feature_Rows.as_str()),
			("PROFILE_ROWS", Profile_Rows.as_str()),
			("PROFILE_NAME_ROWS", Profile_Name_Rows.as_str()),
			("PROFILE_NAME_HELPER", Name_Helper),
			("PROFILE_NAME", Name_Expression),
		],
	)
}

/// Render the generated Sky TypeScript defines compatibility projection: a
/// re-export of the Common runtime capability API (one generated projection,
/// no second per-profile table).
pub fn Render_TS(Core: &Core) -> String {
	let Schema_Text = Core.Schema.as_str();

	::Generator::Render::Template::Fill(
		include_str!("Render/TypeScript.template"),
		&[
			("CLASSIFICATION", ::FeatureCore::Model::Runtime_Classification),
			("SCHEMA_TEXT", Schema_Text),
		],
	)
}

/// Fill the canonical `Land.Certificate/1` provenance fields from the core.
pub fn Stamp(
	Input: &super::Derive::Input,

	Core: &Core,

	Certificate: &mut Hosted::Derivation::Certificate,
) {
	use Hosted::Certificate::{DigestRow, Invariant};

	Hosted::Provenance::Emit::Attach(
		&Hosted::Provenance::Emit::Generator::New(
			"Maintain FeatureCore",
			Contract::Version,
			Contract::DomainID,
			"cargo run -q -p Maintain -- FeatureCore",
		),
		Certificate,
	);

	let Missing = |Path: &str| {
		DigestRow {
			Path: Path.to_string(),

			Kind: String::from("Missing"),

			SHA256: String::new(),

			Bytes: 0,

			Policy: String::new(),
		}
	};

	let mut Inputs: Vec<DigestRow> = Vec::new();

	for Relative in Contract::FingerprintFiles {
		Inputs.push(
			DigestRow::From_File(&Input.Root, Relative)
				.unwrap_or_else(|_| Missing(Relative)),
		);
	}

	for Relative in Contract::FingerprintDirectories {
		let Files = Contract::Directory_Files(&Input.Root, Relative)
			.unwrap_or_default();

		for File in Files {
			Inputs.push(
				DigestRow::From_File(&Input.Root, &File)
					.unwrap_or_else(|_| Missing(&File)),
			);
		}
	}

	Certificate.Inputs = Inputs;

	let mut Outputs: Vec<DigestRow> = Vec::new();

	Outputs.push(
		DigestRow::From_Text(Contract::RuntimeModule, &Render_Rust(Core))
			.With_Policy("CheckedIn"),
	);

	Outputs.push(
		DigestRow::From_Text(Contract::DefinesModule, &Render_TS(Core))
			.With_Policy("CheckedIn"),
	);

	Outputs.push(
		DigestRow::From_Text(
			Contract::CapabilityTypeScriptModule,
			&Render_Capability_TS(Core),
		)
		.With_Policy("CheckedIn"),
	);

	Outputs.push(
		DigestRow::From_Text(
			Contract::RuntimeTypeScriptModule,
			&Render_Runtime_TS(Core),
		)
		.With_Policy("CheckedIn"),
	);

	Outputs.push(
		DigestRow::From_Text(
			Contract::ServicePlanModule,
			&super::ServicePlan::Render_Rust(Core),
		)
		.With_Policy("CheckedIn"),
	);

	Outputs.push(
		DigestRow::From_Text(
			Contract::ServicePlanTypeScriptModule,
			&super::ServicePlan::Render_TS(Core),
		)
		.With_Policy("CheckedIn"),
	);

	match super::ProfileSurfaces::Matrix_Of(Core, &Input.Root) {
		Ok(Matrix) => {
			Outputs.push(
				DigestRow::From_Text(
					Contract::ProfileSurfacesModule,
					&super::ProfileSurfaces::Render_Rust(&Matrix),
				)
				.With_Policy("CheckedIn"),
			);

			Outputs.push(
				DigestRow::From_Text(
					Contract::ProfileSurfacesTypeScriptModule,
					&super::ProfileSurfaces::Render_TS(&Matrix),
				)
				.With_Policy("CheckedIn"),
			);
		},

		Err(_) => {
			Outputs.push(Missing(Contract::ProfileSurfacesModule));

			Outputs.push(Missing(Contract::ProfileSurfacesTypeScriptModule));
		},
	}

	Certificate.Outputs = Outputs;

	Certificate.Invariants = Core
		.Invariants
		.iter()
		.map(|Each| {
			Invariant {
				ID: Each.ID.clone(),

				Ok: Each.Ok,

				Detail: Each.Detail.clone(),
			}
		})
		.collect();

	let mut Findings: Vec<Hosted::Derivation::Finding> = Vec::new();

	for Each in &Core.Gaps {
		let Finding = Hosted::Derivation::Finding::New(
			Contract::DomainID,
			Hosted::Derivation::Severity::Note,
			"feature-core-gap",
			Each.Detail.clone(),
			Some(Each.ID.as_str()),
		);

		if !Findings.contains(&Finding) {
			Findings.push(Finding);
		}
	}

	Certificate.Findings = Findings;

	let mut Metadata = BBTreeMap::new();

	Metadata.insert(
		String::from("OutputSchema"),
		serde_json::Value::String(Contract::Version.to_string()),
	);

	Metadata.insert(
		String::from("Digest"),
		serde_json::Value::String(Core.Digest.clone()),
	);

	Metadata.insert(
		String::from("Classification"),
		serde_json::Value::String(Core.Classification.clone()),
	);

	Metadata.insert(String::from("Ok"), serde_json::Value::Bool(Core.Ok()));

	Metadata.insert(
		String::from("Counts"),
		serde_json::to_value(&Core.Counts).unwrap_or(serde_json::Value::Null),
	);

	Metadata.insert(
		String::from("Gaps"),
		serde_json::to_value(&Core.Gaps).unwrap_or(serde_json::Value::Null),
	);

	Certificate.Metadata = Metadata;

	Hosted::Certificate::Canonicalize(Certificate);
}

/// The canonical `Land.Certificate/1` certificate artifact for one derived
/// core.
///
/// # Errors
///
/// Returns a message when the input key cannot be computed or the certificate
/// cannot be serialised.
pub fn Certificate_JSON(Root: &Path, Core: &Core) -> Result<String, String> {
	let Input = super::Derive::Input::New(Root);

	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<super::Derive::Domain>(&Input)
		.map_err(|Why| format!("feature core certificate key: {Why}"))?;

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Maintain FeatureCore",
		Contract::Version,
		Contract::DomainID,
		"cargo run -q -p Maintain -- FeatureCore",
	);

	let mut Certificate =
		Hosted::Provenance::Emit::Draft(&Generator, &Key, &[]);

	Stamp(&Input, Core, &mut Certificate);

	Hosted::Provenance::Emit::JSON(&Certificate)
		.map_err(|Cause| format!("feature core certificate: {Cause}"))
}

/// Whether one feature row uses a reactor policy (helper for renderers).
pub fn Is_Reactor_Policy(Policy: Policy) -> bool {
	matches!(Policy, Policy::Reactor | Policy::ReactorUmbrella)
}

use std::fmt::Write as _;
