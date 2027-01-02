//! # Configuration::Profile::CLI::Merge::Flags: shared flag-to-environment mapping and build defaults
//!
//! ## Contract
//!
//! - `Plan_Pairs(EnvironmentOverride, Workbench, NodeVersion, Environment,
//!   Dependency)`: the one ordered flag-to-environment pair list handed to
//!   `Build::Resolution::Plan::Resolve::Fn` (explicit `--Env` first, then
//!   NODE_ENV, NODE_VERSION, Dependency and the chosen Workbench flag).
//! - `Apply_Overrides`: the one environment-map override application used by
//!   `Merge::Overrides::Fn`; clears the workbench flags and BrowserProxy before
//!   applying the same flag pairs.
//! - `Default_Compiler`: insert the shared `Compiler=Rest` default when absent.
//! - `Node_Environment_Production`/`Development`, `Compiler_*`, `Bundle_*`,
//!   `Clean_*`, `Compile_*`: the shared build/run key names and default values;
//!   `NODE_ENV` itself stays owned by `Hosted::Environment::Typed`.
//!
//! ## Limits
//!
//! - Plain data/helpers only; `Common::Environment::Keys` owns the merge
//!   membership slices, `RunSwitch` owns the run switch names/default port.
//! - Does not parse flags or resolve profiles.

/// Node version key.
pub const Node_Version_Key: &str = "NODE_VERSION";

/// Dependency source key.
pub const Dependency_Key: &str = "Dependency";

/// Compiler selection key.
pub const Compiler_Key: &str = "Compiler";

/// Compiler default value.
pub const Compiler_Default: &str = "Rest";

/// Production NODE_ENV value.
pub const Node_Environment_Production: &str = "production";

/// Development NODE_ENV value.
pub const Node_Environment_Development: &str = "development";

/// Bundle flavour key.
pub const Bundle_Key: &str = "Bundle";

/// Clean flavour key.
pub const Clean_Key: &str = "Clean";

/// Compile flavour key.
pub const Compile_Key: &str = "Compile";

/// Bundle default.
pub const Bundle_Default: &str = "true";

/// Clean default.
pub const Clean_Default: &str = "true";

/// Compile default for release profiles.
pub const Compile_Release_Default: &str = "true";

/// Compile default for debug profiles.
pub const Compile_Debug_Default: &str = "false";

/// Browser proxy key cleared when a Workbench override is chosen.
pub const Browser_Proxy_Key: &str = "BrowserProxy";

/// Value written for the chosen workbench flag.
pub const Workbench_Selected_Value: &str = "true";

/// The flag-to-environment pairs for the Workbench, NodeVersion, Environment
/// and Dependency flags in their canonical order.
fn Flag_Pairs(
	Workbench: &Option<String>,

	NodeVersion: &Option<String>,

	EnvironmentName: &Option<String>,

	Dependency: &Option<String>,
) -> Vec<(String, String)> {
	let mut Pairs: Vec<(String, String)> = Vec::new();

	if let Some(Value) = EnvironmentName {
		Pairs.push((
			String::from(Hosted::Environment::Typed::NODE_ENV),
			Value.clone(),
		));
	}

	if let Some(Value) = NodeVersion {
		Pairs.push((String::from(Node_Version_Key), Value.clone()));
	}

	if let Some(Value) = Dependency {
		Pairs.push((String::from(Dependency_Key), Value.clone()));
	}

	if let Some(Value) = Workbench {
		Pairs.push((Value.clone(), String::from(Workbench_Selected_Value)));
	}

	Pairs
}

/// Build the ordered flag-to-environment pair list for plan resolution.
pub fn Plan_Pairs(
	Environment_Override: &[(String, String)],

	Workbench: &Option<String>,

	NodeVersion: &Option<String>,

	EnvironmentName: &Option<String>,

	Dependency: &Option<String>,
) -> Vec<(String, String)> {
	let mut Pairs = Environment_Override.to_vec();

	Pairs.extend(Flag_Pairs(
		Workbench,
		NodeVersion,
		EnvironmentName,
		Dependency,
	));

	Pairs
}

/// Apply the shared flag overrides to one resolved environment map.
pub fn Apply_Overrides(
	mut Environment: BBTreeMap<String, String>,

	Workbench: &Option<String>,

	NodeVersion: &Option<String>,

	EnvironmentName: &Option<String>,

	Dependency: &Option<String>,
) -> BBTreeMap<String, String> {
	let mut Pairs = Flag_Pairs(Workbench, NodeVersion, EnvironmentName, Dependency);

	// `Flag_Pairs` appends the chosen workbench pair last, in plan order; the
	// environment override keeps the original workbench-first insertion order.
	let Workbench_Pair = match Workbench {
		Some(_) => Pairs.pop(),

		None => None,
	};

	if let Some(Chosen) = Workbench {
		for Name in ::RunWorkbench::Names::Const {
			Environment.remove(*Name);
		}

		Environment.remove(Browser_Proxy_Key);

		let (Key, Value) = Workbench_Pair.unwrap_or_else(|| {
			(Chosen.clone(), String::from(Workbench_Selected_Value))
		});

		Environment.insert(Key, Value);
	}

	for (Key, Value) in Pairs {
		Environment.insert(Key, Value);
	}

	Environment
}

/// Insert the shared compiler default when no layer supplied one.
pub fn Default_Compiler(Environment: &mut BBTreeMap<String, String>) {
	Environment
		.entry(String::from(Compiler_Key))
		.or_insert_with(|| String::from(Compiler_Default));
}

use bbtree::unsync::BBTreeMap;
