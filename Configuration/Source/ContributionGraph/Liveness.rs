//! # ContributionGraph::Liveness: contribution gates over the profile matrix
//!
//! ## Contract
//!
//! - `Profiles() -> Vec<ProfileRow>`: snapshots the compiled profile
//!   descriptors (`Build::Resolution::Profile_Descriptor::All`), the canonical
//!   single source for every profile's shell, workbench, extension host and
//!   Cargo features.
//! - `Live_Entries(<Shell>, <Workbench>)`: the workbench entry modules live for
//!   a profile (`common` plus `desktop` or `web`; empty when the workbench is
//!   absent).
//! - `Reachable_Sides(<Shell>, <Workbench>, <ExtensionHost>)`: the runtime
//!   sides (`browser` when a workbench exists, `node` when an extension host or
//!   Node shell exists).
//! - `Module_Live`, `Extension_Live`, `Side_Live`: the three gate primitives
//!   every node's `LiveProfiles` count is evaluated from.
//! - `Gates() -> Vec<GateDefinition>`: the documented gate expressions.
//!
//! ## Limits
//!
//! - The desktop/web split is the shell policy (`Tauri`/`Electron` with a
//!   bundled/static/desktop/embedded workbench is `desktop`, every other
//!   workbench profile is `web`), not a runtime probe.
//! - Overlays are not folded here: they change IPC tiers, not which workbench
//!   entry or extension host exists; the profile's Cargo features are carried
//!   on every row for downstream overlay joins.

use serde::{Deserialize, Serialize};
use ::ContributionGraph::Model::GateDefinition;

/// One compiled profile's contribution-relevant dimensions.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileRow {
	pub Name: String,

	pub Shell: String,

	pub Workbench: String,

	pub ExtensionHost: String,

	pub Product: String,

	pub Variant: String,

	pub Features: Vec<String>,

	pub ReachableSides: Vec<String>,

	pub LiveEntries: Vec<String>,
}

/// Whether a profile has a workbench renderer at all.
pub fn Workbench_Present(Workbench: &str) -> bool { Workbench != "None" }

/// Whether a profile runs the desktop workbench entry.
pub fn Desktop(Shell: &str, Workbench: &str) -> bool {
	matches!(Shell, "Tauri" | "Electron")
		&& matches!(Workbench, "Bundled" | "Static" | "Desktop" | "Embedded")
}

/// The workbench entry modules live for a profile.
pub fn Live_Entries(Shell: &str, Workbench: &str) -> Vec<String> {
	if !Workbench_Present(Workbench) {
		return Vec::new();
	}

	let mut Out = vec![String::from("common")];

	if Desktop(Shell, Workbench) {
		Out.push(String::from("desktop"));
	} else {
		Out.push(String::from("web"));
	}

	Out
}

/// The runtime sides reachable for a profile.
pub fn Reachable_Sides(
	Shell: &str,

	Workbench: &str,

	ExtensionHost: &str,
) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	if Workbench_Present(Workbench) {
		Out.push(String::from("browser"));
	}

	if ExtensionHost != "None" || Shell == "Node" {
		Out.push(String::from("node"));
	}

	Out
}

/// Whether a module reachable in `ReachableIn` is live for `Profile`.
pub fn Module_Live(ReachableIn: &[String], Profile: &ProfileRow) -> bool {
	ReachableIn
		.iter()
		.any(|Side| Profile.LiveEntries.iter().any(|Entry| Entry == Side))
}

/// Whether a built-in extension is live for `Profile`.
pub fn Extension_Live(Profile: &ProfileRow, Main: &str, Browser: &str) -> bool {
	let Browser_Side = Workbench_Present(&Profile.Workbench);

	let Node_Side = Profile.ReachableSides.iter().any(|Each| Each == "node");

	let Has_Main = !Main.is_empty();

	let Has_Browser = !Browser.is_empty();

	if Has_Main && Node_Side {
		return true;
	}

	if Has_Browser && Browser_Side {
		return true;
	}

	if !Has_Main && !Has_Browser {
		return Browser_Side || Node_Side;
	}

	false
}

/// Whether a fact row's source side is live for `Profile`.
pub fn Side_Live(Side: &str, Profile: &ProfileRow) -> bool {
	match Side {
		"browser" => Workbench_Present(&Profile.Workbench),

		"node" => Profile.ReachableSides.iter().any(|Each| Each == "node"),

		_ => {
			Workbench_Present(&Profile.Workbench)
				|| Profile.ReachableSides.iter().any(|Each| Each == "node")
		},
	}
}

/// Snapshot the compiled profile descriptors.
pub fn Profiles() -> Vec<ProfileRow> {
	crate::Build::Resolution::Profile_Descriptor::All()
		.iter()
		.map(|Each| {
			ProfileRow {
				Name: Each.Name.to_string(),
				Shell: Each.Shell.to_string(),
				Workbench: Each.Workbench.to_string(),
				ExtensionHost: Each.ExtensionHost.to_string(),
				Product: Each.Product.to_string(),
				Variant: Each.Variant.to_string(),
				Features: Each
					.Features
					.iter()
					.map(|Feature| (*Feature).to_string())
					.collect(),
				ReachableSides: Reachable_Sides(
					Each.Shell,
					Each.Workbench,
					Each.ExtensionHost,
				),
				LiveEntries: Live_Entries(Each.Shell, Each.Workbench),
			}
		})
		.collect()
}

/// The documented gate expressions emitted into the report and projections.
pub fn Gates() -> Vec<GateDefinition> {
	vec![
		GateDefinition {
			Kind: String::from("WorkbenchModule"),

			Expression: String::from(
				"ReachableIn intersects LiveEntries, where LiveEntries = common + (desktop when Shell in [Tauri,Electron] and Workbench in [Bundled,Static,Desktop,Embedded], else web) and is empty when Workbench = None",
			),
		},
		GateDefinition {
			Kind: String::from("Command"),

			Expression: String::from(
				"module in reachable workbench graph -> module gate; otherwise Side browser = Workbench != None, Side node = node in ReachableSides, both/unknown = either",
			),
		},
		GateDefinition {
			Kind: String::from("Menu"),

			Expression: String::from(
				"source row -> module gate; manifest row -> owning extension gate",
			),
		},
		GateDefinition {
			Kind: String::from("Keybinding"),

			Expression: String::from(
				"source row -> module gate; manifest row -> owning extension gate",
			),
		},
		GateDefinition {
			Kind: String::from("Configuration"),

			Expression: String::from(
				"source key -> module gate; manifest key -> owning extension gate",
			),
		},
		GateDefinition {
			Kind: String::from("View"),

			Expression: String::from(
				"source view -> module gate; manifest view -> owning extension gate",
			),
		},
		GateDefinition {
			Kind: String::from("ViewContainer"),

			Expression: String::from(
				"source container -> module gate; manifest container -> owning extension gate",
			),
		},
		GateDefinition {
			Kind: String::from("ContextKey"),

			Expression: String::from("declaring module gate"),
		},
		GateDefinition {
			Kind: String::from("APIProposal"),

			Expression: String::from("any enabling built-in extension is live"),
		},
		GateDefinition {
			Kind: String::from("ActivationEvent"),

			Expression: String::from("owning extension gate"),
		},
		GateDefinition {
			Kind: String::from("ExtensionDependency"),

			Expression: String::from("from-extension gate"),
		},
		GateDefinition {
			Kind: String::from("Language"),

			Expression: String::from("any owning extension is live"),
		},
		GateDefinition {
			Kind: String::from("Grammar"),

			Expression: String::from("owning extension gate"),
		},
		GateDefinition {
			Kind: String::from("Theme"),

			Expression: String::from(
				"owning extension gate; a theme needs a workbench renderer",
			),
		},
		GateDefinition {
			Kind: String::from("Extension"),

			Expression: String::from(
				"(Main non-empty and node in ReachableSides) or (Browser non-empty and Workbench != None) or (neither and (Workbench != None or node in ReachableSides))",
			),
		},
		GateDefinition {
			Kind: String::from("ExtensionPoint"),

			Expression: String::from("declaring module gate"),
		},
	]
}
