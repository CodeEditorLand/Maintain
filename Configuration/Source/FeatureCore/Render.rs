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
//!   rows or build-time defines.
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
//!   duplicating the capability vocabulary.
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
pub fn Digest_Of(Core:&Core) -> Result<String, String> {
	let mut Copy = Core.clone();

	Copy.Digest.clear();

	let Text = serde_json::to_string(&Copy)
		.map_err(|Cause| format!("feature core digest: {Cause}"))?;

	Ok(Hosted::Digest::Bytes::Fn(Text.as_bytes()))
}

/// A Rust string literal for deterministic generated text.
fn R(Text:&str) -> String {
	serde_json::to_string(Text).unwrap_or_else(|_| String::from("\"\""))
}

/// A `&'static [&'static str]` literal.
fn Array(Values:&[String]) -> String {
	let mut Out = String::from("&[");

	for (Index, Each) in Values.iter().enumerate() {
		if Index > 0 {
			Out.push_str(", ");
		}

		Out.push_str(&R(Each));
	}

	Out.push(']');

	Out
}

/// A `&'static [(&'static str, &'static str)]` literal.
fn Pairs(Values:&BBTreeMap<String, String>) -> String {
	let mut Out = String::from("&[");

	for (Index, (Key, Value)) in Values.iter().enumerate() {
		if Index > 0 {
			Out.push_str(", ");
		}

		let _ = write!(Out, "({}, {})", R(Key), R(Value));
	}

	Out.push(']');

	Out
}

/// The `ReactorFeature` / `NonReactorFeature` Cargo-feature selectors of one
/// registry row.
fn Selectors(Row:&FeatureRow) -> (&'static str, &'static str) {
	if Resolve::Is_Reactor_Feature(Row) { (Row.ID, "") } else { ("", Row.ID) }
}

/// A `&'static [u8]` literal of compact feature indices.
fn Bytes(Values:&[u8]) -> String {
	let mut Out = String::from("&[");

	for (Index, Each) in Values.iter().enumerate() {
		if Index > 0 {
			Out.push_str(", ");
		}

		let _ = write!(Out, "{Each}");
	}

	Out.push(']');

	Out
}

/// A Rust expression for one implementation string: the shared defaults
/// reference the generated constants so each long literal appears once.
fn Implementation_Expression(Text:&str) -> String {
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

/// The shared active-path implementation and availability of one registry row.
fn Runtime_Fields(Owner:&str, ID:&str) -> (&'static str, &'static str) {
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
	Core:&Core,

	Snapshot:&FeatureSnapshot,

	Index_Of:&BBTreeMap<String, u8>,
) -> (Vec<u8>, Vec<u8>) {
	let mut Enabled:Vec<u8> = Vec::new();

	let mut Inactive:Vec<u8> = Vec::new();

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
pub fn Render_Rust(Core:&Core) -> String {
	let mut Features = String::new();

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

		Features.push_str("\tFeatureDef {\n");

		let _ = write!(Features, "\t\tID:{},\n", R(&Def.ID));

		let _ = write!(Features, "\t\tOwner:{},\n", R(&Def.Owner));

		let _ = write!(Features, "\t\tDomain:{},\n", R(&Def.Domain));

		let _ = write!(Features, "\t\tStrategy:{},\n", R(Def.Strategy.Key()));

		let _ =
			write!(Features, "\t\tReactorFeature:{},\n", R(Reactor_Feature));

		let _ = write!(
			Features,
			"\t\tNonReactorFeature:{},\n",
			R(Non_Reactor_Feature)
		);

		let _ = write!(
			Features,
			"\t\tImplementation:{},\n",
			Implementation_Expression(Implementation)
		);

		let _ = write!(Features, "\t\tAvailability:{},\n", R(Availability));

		let _ = write!(Features, "\t\tProfiles:{},\n", Array(&Def.Profiles));

		let _ = write!(Features, "\t\tFlavors:{},\n", Array(&Def.Flavors));

		let _ = write!(Features, "\t\tSummary:{},\n", R(&Def.Summary));

		Features.push_str("\t},\n");
	}

	let mut Capabilities = String::new();

	for Def in &Core.Capabilities {
		Capabilities.push_str("\tCapabilityDef {\n");

		let _ = write!(Capabilities, "\t\tID:{},\n", R(&Def.ID));

		let _ = write!(Capabilities, "\t\tName:{},\n", R(&Def.Name));

		let _ = write!(Capabilities, "\t\tDomain:{},\n", R(&Def.Domain));

		let _ = write!(Capabilities, "\t\tDefault:{},\n", R(&Def.Default));

		let _ = write!(Capabilities, "\t\tValues:{},\n", Array(&Def.Values));

		let _ =
			write!(Capabilities, "\t\tStrategy:{},\n", R(Def.Strategy.Key()));

		Capabilities.push_str("\t},\n");
	}

	let mut Profiles = String::new();

	let mut Index_Of:BBTreeMap<String, u8> = BBTreeMap::new();

	for (Index, Def) in Core.Features.iter().enumerate() {
		if Index > u8::MAX as usize {
			panic!(
				"feature `{}` ({}) index {Index} exceeds the compact u8 feature-index range",
				Def.ID, Def.Owner
			);
		}

		Index_Of.insert(format!("{}::{}", Def.Owner, Def.ID), Index as u8);
	}

	for Snapshot in &Core.Profiles {
		Profiles.push_str("\tProfileSnapshot {\n");

		let _ = write!(Profiles, "\t\tName:{},\n", R(&Snapshot.Profile));

		let _ = write!(Profiles, "\t\tBase:{},\n", R(&Snapshot.Base));

		let _ = write!(Profiles, "\t\tFlavor:{},\n", R(&Snapshot.Flavor));

		let _ = write!(Profiles, "\t\tShell:{},\n", R(&Snapshot.Shell));

		let _ = write!(Profiles, "\t\tWorkbench:{},\n", R(&Snapshot.Workbench));

		let _ = write!(
			Profiles,
			"\t\tExtensionHost:{},\n",
			R(&Snapshot.ExtensionHost)
		);

		let _ = write!(Profiles, "\t\tTransport:{},\n", R(&Snapshot.Transport));

		let _ = write!(Profiles, "\t\tReactor:{},\n", Snapshot.Reactor);

		let _ = write!(
			Profiles,
			"\t\tCargoProfile:{},\n",
			R(&Snapshot.CargoProfile)
		);

		let (Enabled, Inactive) = Compact_Profile(Core, Snapshot, &Index_Of);

		let _ = write!(Profiles, "\t\tEnabled:{},\n", Bytes(&Enabled));

		let _ = write!(Profiles, "\t\tInactive:{},\n", Bytes(&Inactive));

		let _ = write!(
			Profiles,
			"\t\tCapabilities:{},\n",
			Pairs(&Snapshot.Capabilities)
		);

		let _ = write!(
			Profiles,
			"\t\tCargoFeatures:{},\n",
			Array(&Snapshot.CargoFeatures)
		);

		Profiles.push_str("\t},\n");
	}

	let mut Report_Order = String::new();

	for Name in ::FeatureCore::Registry::REPORT_ORDER {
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
			("FEATURES", Features.as_str()),
			("CAPABILITIES", Capabilities.as_str()),
			("PROFILES", Profiles.as_str()),
			("RUNTIME", Runtime.as_str()),
			("REPORT_ORDER", Report_Order.as_str()),
		],
	)
}

/// Look up the registry row of one feature by its unique `(Owner, ID)` key.
fn Registry_Row(Owner:&str, ID:&str) -> Option<&'static FeatureRow> {
	::FeatureCore::Registry::Find_Feature_Of(Owner, ID)
}

/// A deterministic Rust identifier for a registry feature ID.
fn Ident(Text:&str) -> String {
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
		let Eliminated:&[&str] = &[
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
fn Unique_Sorted(Values:impl Iterator<Item = String>) -> Vec<String> {
	let mut Out:Vec<String> = Values.collect();

	Out.sort();

	Out.dedup();

	Out
}

/// A comma-separated list of Rust string literals.
fn Quoted(Values:&[String]) -> String {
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
fn Runtime_Rust(Core:&Core) -> String {
	let Mountain:Vec<&::FeatureCore::Model::FeatureDef> =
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
pub fn Render_Capability_TS(Core:&Core) -> String {
	let mut Capability_Object = String::new();

	for (Index, Each) in Core.Capabilities.iter().enumerate() {
		if Index > 0 {
			Capability_Object.push_str(",\n");
		}

		let _ = write!(Capability_Object, "\t{}: {}", Each.Name, R(&Each.Name));
	}

	let mut Capability_List = String::new();

	for (Index, Each) in Core.Capabilities.iter().enumerate() {
		if Index > 0 {
			Capability_List.push_str(",\n");
		}

		let _ = write!(Capability_List, "\t{}", R(&Each.Name));
	}

	let mut Capability_Domain = String::new();

	for (Index, Each) in Core.Capabilities.iter().enumerate() {
		if Index > 0 {
			Capability_Domain.push_str(",\n");
		}

		let _ =
			write!(Capability_Domain, "\t{}: {}", Each.Name, R(&Each.Domain));
	}

	let mut Capability_Default = String::new();

	for (Index, Each) in Core.Capabilities.iter().enumerate() {
		if Index > 0 {
			Capability_Default.push_str(",\n");
		}

		let _ =
			write!(Capability_Default, "\t{}: {}", Each.Name, R(&Each.Default));
	}

	let mut Capability_Values = String::new();

	for (Index, Each) in Core.Capabilities.iter().enumerate() {
		if Index > 0 {
			Capability_Values.push_str(",\n");
		}

		let _ = write!(Capability_Values, "\t{}: [", Each.Name);

		for (Value_Index, Value) in Each.Values.iter().enumerate() {
			if Value_Index > 0 {
				Capability_Values.push_str(", ");
			}

			Capability_Values.push_str(&R(Value));
		}

		Capability_Values.push(']');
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
			("CAPABILITY_NAMES", Capability_List.as_str()),
			("CAPABILITY_DOMAIN", Capability_Domain.as_str()),
			("CAPABILITY_DEFAULT", Capability_Default.as_str()),
			("CAPABILITY_VALUES", Capability_Values.as_str()),
		],
	)
}

/// Render the Common TypeScript runtime capability API.
pub fn Render_Runtime_TS(Core:&Core) -> String {
	let mut Feature_IDs:Vec<String> = Vec::new();

	for Each in &Core.Features {
		if !Feature_IDs.contains(&Each.ID) {
			Feature_IDs.push(Each.ID.clone());
		}
	}

	let mut Feature_Object = String::new();

	for (Index, Each) in Feature_IDs.iter().enumerate() {
		if Index > 0 {
			Feature_Object.push_str(",\n");
		}

		let _ = write!(Feature_Object, "\t{}: {}", Each, R(Each));
	}

	let mut Feature_List = String::new();

	for (Index, Each) in Feature_IDs.iter().enumerate() {
		if Index > 0 {
			Feature_List.push_str(",\n");
		}

		let _ = write!(Feature_List, "\t{}", R(Each));
	}

	let mut Profile_Names = String::new();

	for (Index, Each) in Core.Profiles.iter().enumerate() {
		if Index > 0 {
			Profile_Names.push_str(",\n");
		}

		let _ = write!(Profile_Names, "\t{}", R(&Each.Profile));
	}

	let mut Cargo_Feature_Values:Vec<Vec<String>> = Vec::new();

	let mut Cargo_Feature_Index:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Capability_Values:Vec<Vec<(String, String)>> = Vec::new();

	let mut Capability_Index:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Feature_Values:Vec<Vec<String>> = Vec::new();

	let mut Feature_Index:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Profile_Flavor = String::new();

	let mut Profile_Reactor = String::new();

	let mut Profile_Base = String::new();

	let mut Profile_Kind = String::new();

	let mut Profile_Build = String::new();

	let mut Profile_Capabilities = String::new();

	let mut Profile_Features = String::new();

	for Snapshot in &Core.Profiles {
		let _ = write!(
			Profile_Flavor,
			"\t{}: {},\n",
			R(&Snapshot.Profile),
			R(&Snapshot.Flavor)
		);

		let _ = write!(
			Profile_Reactor,
			"\t{}: {},\n",
			R(&Snapshot.Profile),
			Snapshot.Reactor
		);

		let _ = write!(
			Profile_Base,
			"\t{}: {},\n",
			R(&Snapshot.Profile),
			R(&Snapshot.Base)
		);

		let _ = write!(
			Profile_Kind,
			"\t{}: {{ Shell: {}, Workbench: {}, ExtensionHost: {}, Transport: {} }},\n",
			R(&Snapshot.Profile),
			R(&Snapshot.Shell),
			R(&Snapshot.Workbench),
			R(&Snapshot.ExtensionHost),
			R(&Snapshot.Transport)
		);

		let Features:Vec<String> = Snapshot.CargoFeatures.clone();

		let Feature_Key = Features.join("\u{1}");

		let Feature_Ref = match Cargo_Feature_Index.get(&Feature_Key) {
			Some(Index) => *Index,

			None => {
				let Index = Cargo_Feature_Values.len();

				Cargo_Feature_Values.push(Features);

				Cargo_Feature_Index.insert(Feature_Key, Index);

				Index
			},
		};

		let _ = write!(
			Profile_Build,
			"\t{}: {{ CargoProfile: {}, Reactor: {}, CargoFeatures: [...CargoFeatures_{Feature_Ref}] }},\n",
			R(&Snapshot.Profile),
			R(&Snapshot.CargoProfile),
			Snapshot.Reactor,
		);

		let Capability_Rows:Vec<(String, String)> = Snapshot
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

		let _ = write!(
			Profile_Capabilities,
			"\t{}: {{ ...ProfileCapabilities_{Capability_Ref} }},\n",
			R(&Snapshot.Profile)
		);

		let Enabled:Vec<String> = Snapshot
			.Features
			.iter()
			.filter(|Each| Each.Enabled)
			.map(|Each| Each.ID.clone())
			.collect();

		let Enabled_Key = Enabled.join("\u{1}");

		let Enabled_Ref = match Feature_Index.get(&Enabled_Key) {
			Some(Index) => *Index,

			None => {
				let Index = Feature_Values.len();

				Feature_Values.push(Enabled);

				Feature_Index.insert(Enabled_Key, Index);

				Index
			},
		};

		let _ = write!(
			Profile_Features,
			"\t{}: [...ProfileFeatures_{Enabled_Ref}],\n",
			R(&Snapshot.Profile)
		);
	}

	let mut Cargo_Feature_Consts = String::new();

	for (Index, Values) in Cargo_Feature_Values.iter().enumerate() {
		let _ = write!(
			Cargo_Feature_Consts,
			"const CargoFeatures_{Index}: readonly string[] = ["
		);

		for (Value_Index, Each) in Values.iter().enumerate() {
			if Value_Index > 0 {
				Cargo_Feature_Consts.push_str(", ");
			}

			Cargo_Feature_Consts.push_str(&R(Each));
		}

		Cargo_Feature_Consts.push_str("];\n\n");
	}

	let mut Capability_Consts = String::new();

	for (Index, Values) in Capability_Values.iter().enumerate() {
		let _ = write!(
			Capability_Consts,
			"const ProfileCapabilities_{Index}: Record<string, string> = {{ "
		);

		for (Value_Index, (Key, Value)) in Values.iter().enumerate() {
			if Value_Index > 0 {
				Capability_Consts.push_str(", ");
			}

			let _ = write!(Capability_Consts, "{}: {}", R(Key), R(Value));
		}

		Capability_Consts.push_str(" };\n\n");
	}

	let mut Feature_Consts = String::new();

	for (Index, Values) in Feature_Values.iter().enumerate() {
		let _ = write!(
			Feature_Consts,
			"const ProfileFeatures_{Index}: readonly string[] = ["
		);

		for (Value_Index, Each) in Values.iter().enumerate() {
			if Value_Index > 0 {
				Feature_Consts.push_str(", ");
			}

			Feature_Consts.push_str(&R(Each));
		}

		Feature_Consts.push_str("];\n\n");
	}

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
			("FEATURE_NAME_OBJECT", Feature_Object.as_str()),
			("FEATURE_NAMES", Feature_List.as_str()),
			("PROFILE_NAMES", Profile_Names.as_str()),
			("PROFILE_FLAVOR", Profile_Flavor.as_str()),
			("PROFILE_REACTOR", Profile_Reactor.as_str()),
			("PROFILE_BASE", Profile_Base.as_str()),
			("PROFILE_KIND", Profile_Kind.as_str()),
			("PROFILE_BUILD", Profile_Build.as_str()),
			("PROFILE_BUILD_VALUES", Cargo_Feature_Consts.as_str()),
			("PROFILE_CAPABILITIES", Profile_Capabilities.as_str()),
			("PROFILE_CAPABILITY_VALUES", Capability_Consts.as_str()),
			("PROFILE_FEATURES", Profile_Features.as_str()),
			("PROFILE_FEATURE_VALUES", Feature_Consts.as_str()),
		],
	)
}

/// Render the generated Sky TypeScript defines compatibility projection: a
/// re-export of the Common runtime capability API (one generated projection,
/// no second per-profile table).
pub fn Render_TS(Core:&Core) -> String {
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
	Input:&super::Derive::Input,

	Core:&Core,

	Certificate:&mut Hosted::Derivation::Certificate,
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

	let Missing = |Path:&str| {
		DigestRow {
			Path:Path.to_string(),

			Kind:String::from("Missing"),

			SHA256:String::new(),

			Bytes:0,

			Policy:String::new(),
		}
	};

	let mut Inputs:Vec<DigestRow> = Vec::new();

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

	let mut Outputs:Vec<DigestRow> = Vec::new();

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

	Certificate.Outputs = Outputs;

	Certificate.Invariants = Core
		.Invariants
		.iter()
		.map(|Each| {
			Invariant {
				ID:Each.ID.clone(),

				Ok:Each.Ok,

				Detail:Each.Detail.clone(),
			}
		})
		.collect();

	let mut Findings:Vec<Hosted::Derivation::Finding> = Vec::new();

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
pub fn Certificate_JSON(Root:&Path, Core:&Core) -> Result<String, String> {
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
pub fn Is_Reactor_Policy(Policy:Policy) -> bool {
	matches!(Policy, Policy::Reactor | Policy::ReactorUmbrella)
}

use std::fmt::Write as _;
