//! # Configuration::Profile::CLI::Inspect::Resolve::Model: the data behind a profile resolution
//!
//! ## Contract
//!
//! - `Struct`: the resolved profile name, the optional Route/Variant summary,
//!   the description, the workbench, and the profile's environment and features
//!   as sorted maps.
//! - `Fn(Name, Config, Route) -> Type<Struct>`: follow the configured alias,
//!   require a declared profile, and include the Route/Variant summary when
//!   `Route` is true and the Route record maps the profile.
//!
//! ## Limits
//!
//! - Does not print anything; `Resolve::Fn` and `Resolve::With_Format` render
//!   the result.
//! - Does not merge templates, the shell or CLI overrides; it reports the
//!   profile as the configuration file declares it.

/// One profile resolution in a format-neutral shape.
pub struct Struct {
	/// The resolved profile name after alias following.
	pub Name:String,

	/// The Route/Variant summary, when requested and mapped.
	pub Route:Option<String>,

	/// The profile description.
	pub Description:Option<String>,

	/// The profile workbench.
	pub Workbench:Option<String>,

	/// The declared environment, sorted by key.
	pub Environment:BBTreeMap<String, String>,

	/// Whether the profile declares an `env` block.
	pub Environment_Declared:bool,

	/// The declared features, sorted by name.
	pub Features:BBTreeMap<String, bool>,

	/// Whether the profile declares a `features` block.
	pub Features_Declared:bool,
}

/// Resolve one profile into its format-neutral shape.
///
/// # Errors
///
/// Returns `Enum::Refused` when the profile is not declared in `Config`.
pub fn Fn(
	Name:&str,

	Config:&Configuration::Struct,

	Route:bool,
) -> Type<Struct> {
	let Resolved =
		crate::Configuration::Profile::CLI::Merge::Alias::Fn(Name, Config);

	let Entry = M!(Take_Some_Or(Config.Profiles.get(&Resolved), Found, {
		return Err(Enum::Refused(format!(
			"Profile '{}' not found.",
			Resolved
		)));
	}));

	// The Route/Variant row from the single Route record, when the profile
	// maps. An absent root or an unmapped profile simply omits the summary.
	let Route_Summary = match Route {
		true => {
			crate::Runtime::Root::Fn::Fn()
				.ok()
				.and_then(|LandRoot| {
					crate::Build::Resolution::Route::Profile::For_Profile::Fn(
						&LandRoot, &Resolved,
					)
					.ok()
					.flatten()
				})
				.map(|Row| {
					crate::Build::Resolution::Route::Output::Summary::Fn(&Row)
				})
		},

		false => None,
	};

	let (Environment, Environment_Declared) = match &Entry.Environment {
		Some(Map) => {
			(
				Map.iter()
					.map(|(Key, Value)| (Key.clone(), Value.clone()))
					.collect(),
				true,
			)
		},

		None => (BBTreeMap::new(), false),
	};

	let (Features, Features_Declared) = match &Entry.Features {
		Some(Map) => {
			(
				Map.iter().map(|(Key, Value)| (Key.clone(), *Value)).collect(),
				true,
			)
		},

		None => (BBTreeMap::new(), false),
	};

	Ok(Struct {
		Name:Resolved,

		Route:Route_Summary,

		Description:Entry.Description.clone(),

		Workbench:Entry.Workbench.clone(),

		Environment,

		Environment_Declared,

		Features,

		Features_Declared,
	})
}

use bbtree::unsync::BBTreeMap;

use crate::{
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::Error::{Enum, Result::Type},
};
