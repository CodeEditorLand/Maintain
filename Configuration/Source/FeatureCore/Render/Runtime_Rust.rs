//! # FeatureCore::Render::Runtime_Rust: one helper leaf of the FeatureCore projection renderer
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Runtime_Rust` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Render the typed runtime capability API module embedded in the Rust
/// projection: compile-time feature constants plus profile/kind/flavor/build
/// and capability queries.
pub(super) fn Fn(Core: &Core) -> String {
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


use super::R::Fn as R;
use super::Ident::Fn as Ident;
use super::Unique_Sorted::Fn as Unique_Sorted;
use super::Quoted::Fn as Quoted;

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
