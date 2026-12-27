//! # Template::Profiles::Resolve: resolve every route profile's environment

/// One route profile with its Cargo profile, real Cargo features and resolved
/// environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
	pub Name:String,

	pub Cargo_Profile:String,

	pub Preset:String,

	pub Variant:String,

	pub Features:Vec<String>,

	pub Environment:HashMap<String, String>,
}

/// Resolve every route profile named by the authored pairings.
///
/// # Errors
///
/// Returns an error when the route table or configuration cannot be read, a
/// route profile has no authored pairing, an authored pairing names no route
/// profile, or one profile's environment cannot be resolved.
pub fn All(
	LandRoot:&Path,

	Config:&Configuration::Struct,

	Pairings:&BBTreeMap<String, Pairing>,
) -> Result<Vec<Resolved>, String> {
	let Rows = All_Profiles(LandRoot)
		.map_err(|Cause| format!("route profiles: {Cause}"))?;

	let mut Out:Vec<Resolved> = Vec::new();

	for Row in &Rows {
		let Pairing = Pairings.get(&Row.Profile).ok_or_else(|| {
			format!(
				"{}: route profile {} has no [pair.{}] entry",
				SourcePath, Row.Profile, Row.Profile
			)
		})?;

		// Every authored route pairing generates two separate builds: the
		// unchanged base profile and its `-reactor` variation. Both are first
		// class generated profiles with their own config, alias and pairing.
		Out.push(One(LandRoot, Config, Row, &Pairing.Cargo_Profile, false)?);

		Out.push(One(LandRoot, Config, Row, &Pairing.Cargo_Profile, true)?);
	}

	for Name in Pairings.keys() {
		if !Rows.iter().any(|Row| Row.Profile == *Name) {
			return Err(format!(
				"{}: [pair.{Name}] names no route profile",
				SourcePath
			));
		}
	}

	Out.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	Ok(Out)
}

/// Resolve one route profile's Cargo profile and environment.
fn One(
	LandRoot:&Path,

	Config:&Configuration::Struct,

	Row:&Route_Row,

	Cargo_Profile:&str,

	Reactor:bool,
) -> Result<Resolved, String> {
	let Route_Environment:HashMap<String, String> = Route_Env_Pairs(Row)
		.into_iter()
		.map(|(Key, Value)| (Key.to_string(), Value))
		.collect();

	let Entry =
		Config.Profiles.get(&Row.Profile).cloned().unwrap_or_else(|| {
			Profile_Entry {
				Description:Some(format!(
					"Route profile for preset {} (single Route record)",
					Row.Preset
				)),

				Workbench:Some(Row.Variant.clone()),

				Environment:Some(Route_Environment.clone()),

				Features:None,
			}
		});

	let Profile_Environment = Dual(&Entry, Config, false, &[], Relevant);

	let Lower = Row.Profile.to_ascii_lowercase();

	let Base = Resolve_Map(
		LandRoot,
		Lower.starts_with("production")
			|| Lower.starts_with("release")
			|| Profile_Environment
				.get("NODE_ENV")
				.is_some_and(|Value| Value == "production"),
		|_| false,
	)
	.map_err(|Cause| format!("profile {}: {Cause}", Row.Profile))?;

	let mut Environment:HashMap<String, String> = Base.into_iter().collect();

	Environment.extend(Profile_Environment);

	for (Key, Value) in Route_Env_Pairs(Row) {
		Environment.insert(Key.to_string(), Value);
	}

	Environment
		.entry(String::from("Compiler"))
		.or_insert_with(|| String::from("Rest"));

	Featureless_Defaults(
		&Row.Profile,
		Entry.Features.is_some(),
		&mut Environment,
	);

	let Decision = Decision_Resolve(&Row.Profile, Some(Row), &Environment)
		.map_err(|Cause| format!("profile {}: {Cause}", Row.Profile))?;

	for (Key, Value) in Decision_Env_Pairs(&Decision) {
		Environment.insert(Key.to_string(), Value);
	}

	// The base profile keeps its original route features. Its `-reactor`
	// variation prepends the Reactor/Proactor umbrella so the alias, pairings
	// manifest and environment carry one canonical feature order.
	let mut Features:Vec<String> = Vec::new();

	if Reactor {
		Features.push(String::from(Route_Features::Reactor_Umbrella));
	}

	Features.extend(
		Route_Features::Fn(LandRoot, Some(Row.Preset.as_str()))
			.map_err(|Cause| format!("profile {}: {Cause}", Row.Profile))?
			.into_iter()
			.map(str::to_string),
	);

	if Route_Features::DevLog(&Row.Profile) {
		Features.push(String::from("DevLog"));
	}

	if Reactor {
		Environment.insert(String::from("CargoFeatures"), Features.join(","));

		Environment.insert(
			String::from("IconVariant"),
			crate::Icon::Variant::Enum::Reactor.Key().to_string(),
		);
	}

	Ok(Resolved {
		Name:match Reactor {
			true => {
				format!("{}{}", Row.Profile, Route_Features::Reactor_Suffix)
			},

			false => Row.Profile.clone(),
		},

		Cargo_Profile:Cargo_Profile.to_string(),

		Preset:Row.Preset.clone(),

		Variant:Row.Variant.clone(),

		Features,

		Environment,
	})
}

use std::{collections::HashMap, path::Path};

use bbtree::unsync::BBTreeMap;

use Compositional::Environment::Resolve::Resolve_Map::Fn as Resolve_Map;

use crate::{
	Build::{
		Contract::Decision::{
			Env_Pairs::Fn as Decision_Env_Pairs,
			Resolve::Fn as Decision_Resolve,
		},
		Driver::CLI::Environment::{
			Featureless_Defaults::Fn as Featureless_Defaults,
			Relevant::Fn as Relevant,
		},
		Resolution::Route::{
			Output::{
				Env_Pairs::Fn as Route_Env_Pairs,
				Features as Route_Features,
			},
			Profile::All_Profiles::Fn as All_Profiles,
			Table::Route_Row::Struct as Route_Row,
		},
	},
	Configuration,
	Configuration::Profile::{
		CLI::Merge::Dual::Fn as Dual,
		Struct as Profile_Entry,
	},
};
use super::Source::{Pairing, SourcePath};
