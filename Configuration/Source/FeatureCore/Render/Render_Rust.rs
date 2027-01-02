//! # FeatureCore::Render::Render_Rust: one public FeatureCore projection renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Render_Rust` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Render the generated runtime Rust table.
pub fn Fn(Core: &Core) -> String {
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
		include_str!("Rust.template"),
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


use super::R::Fn as R;
use super::Selectors::Fn as Selectors;
use super::Unique_Strings::Fn as Unique_Strings;
use super::Unique_Bytes::Fn as Unique_Bytes;
use super::Unique_Pairs::Fn as Unique_Pairs;
use super::Column::Fn as Column;
use super::String_Lists::Fn as String_Lists;
use super::Byte_Lists::Fn as Byte_Lists;
use super::Pair_Lists::Fn as Pair_Lists;
use super::Compact_Profile::Fn as Compact_Profile;
use super::Registry_Row::Fn as Registry_Row;
use super::Runtime_Rust::Fn as Runtime_Rust;
use super::String_Pool::Struct as String_Pool;

use std::fmt::Write as _;
use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::FeatureCore::Model::{
	Core,
	FeatureDef,
	FeatureRow,
	FeatureSnapshot,
	Policy,
};

use super::super::{Contract, Resolve};
