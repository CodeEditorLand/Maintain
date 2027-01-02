//! # Configuration::Profile::CLI::Inspect::Resolve::Model: the data behind a profile resolution
//!
//! ## Contract
//!
//! - `ResolveModelRow`: the resolved profile name, the optional Route/Variant
//!   summary, the description, the workbench, and the profile's environment and
//!   features as sorted maps.
//! - `From_Plan(&Plan::Context, Route) -> Struct`: project the profile the
//!   canonical plan resolved into the format-neutral shape, and include the
//!   Route/Variant summary when `Route` is true and the plan resolved a Route
//!   row.
//!
//! ## Limits
//!
//! - Does not print anything; `Resolve::From_Plan` and
//!   `Resolve::With_Format_From_Plan` render the result.
//! - Does not merge templates, the shell or CLI overrides; it reports the
//!   profile entry the plan resolved (the configured entry, or the Route-record
//!   entry synthesized for a route-only profile).
//! - Does not resolve a profile; `Build::Resolution::Plan::Resolve::Fn` owns that.

/// One profile resolution in a format-neutral shape.
pub struct ResolveModelRow {
	/// The resolved profile name after alias following.
	pub Name: String,

	/// The Route/Variant summary, when requested and mapped.
	pub Route: Option<String>,

	/// The profile description.
	pub Description: Option<String>,

	/// The profile workbench.
	pub Workbench: Option<String>,

	/// The declared environment, sorted by key.
	pub Environment: BBTreeMap<String, String>,

	/// Whether the profile declares an `env` block.
	pub Environment_Declared: bool,

	/// The declared features, sorted by name.
	pub Features: BBTreeMap<String, bool>,

	/// Whether the profile declares a `features` block.
	pub Features_Declared: bool,
}

/// Project one resolved profile into its format-neutral shape.
pub fn From_Plan(
	Context: &crate::Build::Resolution::Plan::Context::Struct,

	Route: bool,
) -> ResolveModelRow {
	let Resolved = Context.Plan.Profile.clone();

	let Entry = &Context.Entry;

	// The Route/Variant summary from the plan's resolved Route row, when the
	// caller asks for it. An unmapped profile simply omits the summary.
	let Route_Summary = match Route {
		true => {
			Context
				.Route
				.as_ref()
				.map(crate::Build::Resolution::Route::Output::Summary::Fn)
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

	ResolveModelRow {
		Name: Resolved,

		Route: Route_Summary,

		Description: Entry.Description.clone(),

		Workbench: Entry.Workbench.clone(),

		Environment,

		Environment_Declared,

		Features,

		Features_Declared,
	}
}

use bbtree::unsync::BBTreeMap;
