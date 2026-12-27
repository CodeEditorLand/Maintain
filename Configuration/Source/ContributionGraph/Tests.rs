//! # ContributionGraph::Tests: focused pure tests for gates and join semantics
//!
//! ## Contract
//!
//! - Exercises the gate primitives, digest determinism, command reference
//!   resolution, implicit activation events, orphan/prune classification and
//!   per-profile liveness without touching the filesystem or building the
//!   workspace.
//!
//! ## Limits
//!
//! - Not a substitute for `Maintain Gate` on the real fact tree; these tests
//!   pin the pure computation only.

use super::{
	Compute,
	Facts::{
		ContributionFact,
		InputFacts,
		ManifestExtension,
		ManifestMenu,
		SourceApiProposal,
		SourceConfigurationKey,
		SourceContextKey,
		SourceWorkbenchModule,
	},
	Liveness::{self, ProfileRow},
	Model::Graph,
};

fn Profile(
	Name:&str,

	Shell:&str,

	Workbench:&str,

	ExtensionHost:&str,
) -> ProfileRow {
	ProfileRow {
		Name:Name.to_string(),
		Shell:Shell.to_string(),
		Workbench:Workbench.to_string(),
		ExtensionHost:ExtensionHost.to_string(),
		Product:String::from("Static"),
		Variant:String::from("test"),
		Features:vec![String::from("RouteWindow")],
		ReachableSides:Liveness::Reachable_Sides(
			Shell,
			Workbench,
			ExtensionHost,
		),
		LiveEntries:Liveness::Live_Entries(Shell, Workbench),
	}
}

fn Empty_Contributions() -> ContributionFact {
	ContributionFact {
		Schema:String::from("Land.VSCodeContributions/1"),
		..Default::default()
	}
}

fn Fixture() -> (InputFacts, Vec<ProfileRow>) {
	let Extension = ManifestExtension {
		ID:String::from("test.ext"),
		Directory:String::from("ext"),
		Version:String::from("1.0.0"),
		Main:String::from("./out/main.js"),
		Commands:vec![String::from("test.cmd")],
		Menus:vec![ManifestMenu {
			Menu:String::from("commandPalette"),
			Command:String::from("test.cmd"),
			When:String::from("editorTextFocus"),
			Group:String::from("navigation"),
		}],
		EnabledApiProposals:vec![String::from("testProposal")],
		..Default::default()
	};

	let mut Contributions = Empty_Contributions();

	Contributions.Extensions.push(Extension);

	Contributions.ConfigurationKeys.push(SourceConfigurationKey {
		Key:String::from("editor.testKey"),
		Type:String::from("boolean"),
		Module:String::from("vs/workbench/foo.ts"),
		Line:10,
	});

	Contributions.ContextKeys.push(SourceContextKey {
		ID:String::from("editorTextFocus"),
		Module:String::from("vs/workbench/foo.ts"),
		Line:11,
		References:2,
	});

	Contributions.ContextKeys.push(SourceContextKey {
		ID:String::from("unusedKey"),
		Module:String::from("vs/workbench/foo.ts"),
		Line:12,
		References:1,
	});

	Contributions.ApiProposals.push(SourceApiProposal {
		ID:String::from("testProposal"),
		Proposal:String::from("https://example.invalid/testProposal.d.ts"),
	});

	Contributions.ApiProposals.push(SourceApiProposal {
		ID:String::from("unusedProposal"),
		Proposal:String::from("https://example.invalid/unusedProposal.d.ts"),
	});

	Contributions.WorkbenchModules.push(SourceWorkbenchModule {
		Module:String::from("vs/workbench/foo.ts"),
		ReachableIn:vec![String::from("common"), String::from("desktop")],
		ImportedBy:vec![String::from("vs/workbench/workbench.desktop.main.ts")],
	});

	let Facts = InputFacts {
		Commands:vec![
			Store::Contract::Command::Type {
				ID:String::from("test.cmd"),
				Module:String::from("vs/workbench/foo.ts"),
				Line:Some(1),
				SourceSHA256:None,
				Side:String::from("browser"),
				Derivation:String::from("test"),
			},
			Store::Contract::Command::Type {
				ID:String::from("dead.cmd"),
				Module:String::from("vs/dead/orphan.ts"),
				Line:Some(2),
				SourceSHA256:None,
				Side:String::from("browser"),
				Derivation:String::from("test"),
			},
		],
		Menus:vec![Store::Inventory::Menu::Type {
			Command:String::from("missing.cmd"),
			Group:String::new(),
			When:String::new(),
			Module:String::from("vs/workbench/foo.ts"),
			Line:Some(3),
		}],
		Keybindings:Vec::new(),
		ExtensionPoints:Vec::new(),
		Contributions,
		Inputs:Vec::new(),
	};

	let Profiles = vec![
		Profile("desktop", "Tauri", "Bundled", "CocoonNode"),
		Profile("headless", "Browser", "None", "None"),
	];

	(Facts, Profiles)
}

#[test]
fn gates_split_desktop_and_web_workbench_entries() {
	assert_eq!(
		Liveness::Live_Entries("Tauri", "Bundled"),
		vec![String::from("common"), String::from("desktop")]
	);

	assert_eq!(
		Liveness::Live_Entries("Browser", "Static"),
		vec![String::from("common"), String::from("web")]
	);

	assert!(Liveness::Live_Entries("Node", "None").is_empty());

	assert!(Liveness::Extension_Live(
		&Profile("browser", "Browser", "None", "WebWorker"),
		"",
		"./out/browser.js",
	));

	assert!(!Liveness::Extension_Live(
		&Profile("headless", "Node", "None", "None"),
		"",
		"./out/browser.js",
	));
}

#[test]
fn join_resolves_references_and_flags_orphans() {
	let (Facts, Profiles) = Fixture();

	let First = Compute::Fn(&Facts, &Profiles);

	let Graph = &First.Graph;

	assert_eq!(Graph.Counts.Commands, 2);

	assert_eq!(Graph.Counts.Profiles, 2);

	assert!(!Graph.Digest.is_empty());

	let Test = Graph
		.Commands
		.iter()
		.find(|Each| Each.ID == "test.cmd")
		.expect("test command");

	assert!(!Test.Orphan);

	assert_eq!(Test.MenuRefs, 1);

	assert_eq!(Test.ActivationRefs, 1);

	assert_eq!(Test.LiveProfiles, 1);

	let Dead = Graph
		.Commands
		.iter()
		.find(|Each| Each.ID == "dead.cmd")
		.expect("dead command");

	assert!(Dead.Orphan);

	assert_eq!(Dead.LiveProfiles, 0);

	let Implicit = Graph
		.ActivationEvents
		.iter()
		.find(|Each| Each.Event == "onCommand:test.cmd")
		.expect("implicit onCommand activation");

	assert!(!Implicit.Declared);

	let Unresolved = Graph
		.Menus
		.iter()
		.find(|Each| Each.Command == "missing.cmd")
		.expect("unresolved menu");

	assert!(!Unresolved.CommandKnown);

	assert!(Unresolved.Orphan);

	assert!(Graph.Orphans.iter().any(|Each| {
		Each.Kind == "Menu" && Each.Reason.contains("missing.cmd")
	}));

	assert!(Graph.PruneCandidates.iter().any(|Each| {
		Each.Kind == "WorkbenchModule"
			&& Each.ID == "vs/dead/orphan.ts"
			&& Each.Confidence == "High"
	}));

	assert!(
		Graph.PruneCandidates.iter().any(|Each| {
			Each.Kind == "ContextKey" && Each.ID == "unusedKey"
		})
	);

	assert!(!Graph.PruneCandidates.iter().any(|Each| {
		Each.Kind == "ContextKey" && Each.ID == "editorTextFocus"
	}));

	assert!(Graph.PruneCandidates.iter().any(|Each| {
		Each.Kind == "ApiProposal" && Each.ID == "unusedProposal"
	}));
}

#[test]
fn liveness_counts_follow_the_profile_gates() {
	let (Facts, Profiles) = Fixture();

	let Computed = Compute::Fn(&Facts, &Profiles);

	let Desktop = Computed
		.Graph
		.Liveness
		.iter()
		.find(|Each| Each.Profile == "desktop")
		.expect("desktop liveness");

	let Headless = Computed
		.Graph
		.Liveness
		.iter()
		.find(|Each| Each.Profile == "headless")
		.expect("headless liveness");

	assert_eq!(Desktop.LiveCommands, 1);

	assert_eq!(Desktop.LiveModules, 1);

	assert_eq!(Desktop.LiveConfigurations, 1);

	assert_eq!(Desktop.LiveExtensions, 1);

	assert_eq!(Headless.LiveCommands, 0);

	assert_eq!(Headless.LiveModules, 0);

	assert_eq!(Headless.LiveExtensions, 0);
}

#[test]
fn digest_is_deterministic_and_changes_with_input() {
	let (Facts, Profiles) = Fixture();

	let First = Compute::Fn(&Facts, &Profiles).Graph;

	let Second = Compute::Fn(&Facts, &Profiles).Graph;

	assert_eq!(First.Digest, Second.Digest);

	assert_eq!(Compute::Digest_Of(&First), First.Digest);

	let mut Changed = Facts;

	Changed.Contributions.ContextKeys.push(SourceContextKey {
		ID:String::from("anotherKey"),
		Module:String::from("vs/workbench/foo.ts"),
		Line:20,
		References:1,
	});

	let Third = Compute::Fn(&Changed, &Profiles).Graph;

	assert_ne!(First.Digest, Third.Digest);
}

fn _Unused(_:Graph) {}

#[test]
fn compact_liveness_projection_is_small_and_profile_only() {
	let (Facts, Profiles) = Fixture();

	let Graph = Compute::Fn(&Facts, &Profiles).Graph;

	let Compact = super::Render::Liveness_TypeScript(&Graph);

	assert_eq!(Compact, super::Render::Liveness_TypeScript(&Graph));

	assert!(Compact.contains("export const PROFILES"));

	assert!(Compact.contains("export const GATES"));

	assert!(Compact.contains("export function Profile("));

	assert!(Compact.contains("export function ModuleLive("));

	assert!(Compact.contains("export function ExtensionLive("));

	for Table in [
		"export const COMMANDS",
		"export const MODULES",
		"export const EXTENSIONS",
		"export const ORPHANS",
		"export function IsLive(",
	] {
		assert!(
			!Compact.contains(Table),
			"compact liveness projection must not carry `{Table}`"
		);
	}

	let Full = super::Render::TypeScript(&Graph);

	assert!(Full.contains("export const MODULES"));

	assert!(Full.len() > Compact.len());
}
