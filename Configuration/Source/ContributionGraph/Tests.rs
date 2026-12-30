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
	DCE,
	Liveness::{self, ProfileRow},
};

use ::ContributionGraph::{
	Facts::{
		ContributionFact,
		InputFacts,
		ManifestExtension,
		ManifestMenu,
		SourceAPIProposal,
		SourceConfigurationKey,
		SourceContextKey,
		SourceWorkbenchModule,
	},
	Model::{Graph, ModuleNode, PruneCandidate},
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

		ImplicitActivationEvents:vec![String::from("onCommand:test.cmd")],

		NormalizedActivationEvents:vec![String::from("onCommand:test.cmd")],

		Menus:vec![ManifestMenu {
			Menu:String::from("commandPalette"),

			Command:String::from("test.cmd"),

			When:String::from("editorTextFocus"),

			Group:String::from("navigation"),
		}],

		EnabledAPIProposals:vec![String::from("testProposal")],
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

	Contributions.APIProposals.push(SourceAPIProposal {
		ID:String::from("testProposal"),
		Proposal:String::from("https://example.invalid/testProposal.d.ts"),
	});

	Contributions.APIProposals.push(SourceAPIProposal {
		ID:String::from("unusedProposal"),
		Proposal:String::from("https://example.invalid/unusedProposal.d.ts"),
	});

	Contributions.WorkbenchModules.push(SourceWorkbenchModule {
		Module:String::from("vs/workbench/foo.ts"),
		ReachableIn:vec![String::from("common"), String::from("desktop")],
		ImportedBy:vec![String::from("vs/workbench/workbench.desktop.main.ts")],
	});

	(
		InputFacts {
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
		},
		vec![
			Profile("desktop", "Tauri", "Bundled", "CocoonNode"),
			Profile("headless", "Browser", "None", "None"),
		],
	)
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

	assert!(
		!Graph
			.ActivationEvents
			.iter()
			.find(|Each| Each.Event == "onCommand:test.cmd")
			.expect("implicit onCommand activation")
			.Declared
	);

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
		Each.Kind == "APIProposal" && Each.ID == "unusedProposal"
	}));
}

#[test]
fn joins_rest_normalized_terminal_profile_and_uri_activation_events() {
	let (mut Facts, Profiles) = Fixture();

	let Extension = &mut Facts.Contributions.Extensions[0];

	Extension.ActivationEvents =
		vec![String::from("onUri"), String::from("onDebugResolve:node")];

	Extension.ImplicitActivationEvents = vec![
		String::from("onCommand:test.cmd"),
		String::from("onTerminalProfile:extension.js-debug.debugTerminal"),
	];

	Extension.NormalizedActivationEvents = vec![
		String::from("onCommand:test.cmd"),
		String::from("onDebugResolve:node"),
		String::from("onTerminalProfile:extension.js-debug.debugTerminal"),
		String::from("onUri:test.ext"),
	];

	let Graph = Compute::Fn(&Facts, &Profiles).Graph;

	let Event = |Name:&str| {
		Graph
			.ActivationEvents
			.iter()
			.find(|Each| Each.Event == Name)
			.unwrap_or_else(|| panic!("missing activation event {Name}"))
	};

	let Terminal = Event("onTerminalProfile:extension.js-debug.debugTerminal");

	assert_eq!(Terminal.Extension, "test.ext");

	assert!(!Terminal.Declared, "terminal profile event is implicit");

	assert!(
		Event("onUri:test.ext").Declared,
		"declared `onUri` normalizes to the scoped event"
	);

	assert!(Event("onDebugResolve:node").Declared);

	assert!(!Event("onCommand:test.cmd").Declared);
}

#[test]
fn does_not_rederive_activation_events_from_contribution_projections() {
	let (mut Facts, Profiles) = Fixture();

	let Extension = &mut Facts.Contributions.Extensions[0];

	Extension.Languages = vec![::ContributionGraph::Facts::ManifestLanguage {
		ID:String::from("lang.bare"),
		..Default::default()
	}];

	Extension.Views = vec![::ContributionGraph::Facts::ManifestView {
		ID:String::from("view.a"),
		..Default::default()
	}];

	Extension.NormalizedActivationEvents =
		vec![String::from("onCommand:test.cmd")];

	let Graph = Compute::Fn(&Facts, &Profiles).Graph;

	assert!(
		!Graph
			.ActivationEvents
			.iter()
			.any(|Each| Each.Event == "onLanguage:lang.bare"),
		"Rest omits onLanguage without a language configuration; the graph must not add it back"
	);

	assert!(
		!Graph
			.ActivationEvents
			.iter()
			.any(|Each| Each.Event == "onView:view.a"),
		"Rest is the single owner of implicit activation-event normalization"
	);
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

	assert!(
		Compact.contains("while (Low <= High)"),
		"profile lookup must binary-search the sorted PROFILES table"
	);

	assert!(Compact.contains("const Row = PROFILES[Middle]!;"));

	assert!(
		!Compact.contains("PROFILES.find("),
		"profile lookup must not linearly scan PROFILES"
	);

	assert!(Compact.contains("export function ModuleLive("));

	assert!(Compact.contains("export function ExtensionLive("));

	assert!(
		Compact.contains("const LivenessStrings: readonly string[] = ["),
		"compact liveness projection shares one string pool"
	);

	assert!(
		!Compact.contains("\"LiveCommands\":"),
		"compact liveness projection must not carry per-row field names"
	);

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

	assert!(Full.contains("export const DIGEST"));

	assert!(Full.contains("export const COUNTS"));

	assert!(Full.contains("export interface CommandRow"));

	for Table in [
		"export const COMMANDS",
		"export const MODULES",
		"export const EXTENSIONS",
		"export const ORPHANS",
		"export function IsLive(",
	] {
		assert!(
			!Full.contains(Table),
			"full projection must not compile in row table `{Table}`"
		);
	}
}

fn Candidate(Kind:&str, ID:&str, Confidence:&str) -> PruneCandidate {
	PruneCandidate {
		Kind:String::from(Kind),

		ID:String::from(ID),

		Reason:String::from("test"),

		Confidence:String::from(Confidence),
	}
}

#[test]
fn dce_plan_keeps_graph_provable_modules_and_marks_only_unreachable_candidates()
{
	let Graph = Graph {
		Digest:String::from("graph-digest"),

		PruneCandidates:vec![
			Candidate("WorkbenchModule", "vs/dead/orphan.ts", "High"),
			Candidate("WorkbenchModule", "vs/dead/other.tsx", "High"),
			Candidate(
				"WorkbenchModule",
				"vs/workbench/workbench.desktop.main.ts",
				"High",
			),
			Candidate("WorkbenchModule", "extensions/foo/bar.ts", "High"),
			Candidate("WorkbenchModule", "vs/workbench/imported.ts", "High"),
			Candidate("WorkbenchModule", "vs/workbench/live.ts", "High"),
			Candidate("Command", "dead.cmd", "Review"),
		],

		WorkbenchModules:vec![
			ModuleNode {
				Module:String::from("vs/workbench/imported.ts"),

				ReachableIn:vec![String::from("common")],

				ImportedBy:vec![String::from(
					"vs/workbench/workbench.desktop.main.ts",
				)],

				FactRefs:2,

				LiveProfiles:1,

				Orphan:false,
			},
			ModuleNode {
				Module:String::from("vs/workbench/live.ts"),

				ReachableIn:vec![String::from("common")],

				ImportedBy:Vec::new(),

				FactRefs:1,

				LiveProfiles:1,

				Orphan:false,
			},
		],
		..Default::default()
	};

	let Plan = DCE::Plan::Fn(&Graph);

	assert_eq!(Plan.Rows.len(), 6, "Review candidates are not module rows");

	assert_eq!(Plan.Candidates, 2);

	assert_eq!(Plan.Kept, 4);

	assert_eq!(Plan.GraphDigest, "graph-digest");

	let Row = |ID:&str| {
		Plan.Rows
			.iter()
			.find(|Each| Each.Module == ID)
			.unwrap_or_else(|| panic!("missing row {ID}"))
	};

	assert_eq!(Row("vs/dead/orphan.ts").Compiled, "vs/dead/orphan.js");

	assert_eq!(Row("vs/dead/orphan.ts").Disposition, "Candidate");

	assert_eq!(Row("vs/dead/orphan.ts").Reason, "graph-unreachable");

	assert_eq!(Row("vs/dead/other.tsx").Compiled, "vs/dead/other.js");

	assert_eq!(
		Row("vs/workbench/workbench.desktop.main.ts").Reason,
		"required-entry"
	);

	assert_eq!(Row("extensions/foo/bar.ts").Reason, "extension-contributed");

	assert_eq!(
		Row("vs/workbench/imported.ts").Reason,
		"imported-by-workbench-module"
	);

	assert_eq!(Row("vs/workbench/live.ts").Reason, "reachable");

	assert!(DCE::Plan::Validate(&Plan).is_ok());

	assert_eq!(DCE::Plan::Fn(&Graph), Plan, "the plan is deterministic");

	let Rendered = DCE::Render::Rust(&Plan);

	assert!(
		Rendered
			.contains("pub const SCHEMA:&str = \"Land.ContributionDCE/1\";")
	);

	assert!(
		Rendered.contains(&format!(
			"pub const PLAN_DIGEST:&str = {:?};",
			Plan.Digest
		))
	);

	assert!(Rendered.contains("pub const ROWS:&[Row] = &Build_Row();"));

	assert!(Rendered.contains("\"vs/dead/orphan.js\""));

	assert!(Rendered.contains("const fn Build_Row() -> [Row; 6] {"));

	assert_eq!(Rendered.matches("\t\"vs/dead/").count(), 4);
}

#[test]
fn dce_plan_rejects_tampered_rows() {
	let Graph = Graph {
		PruneCandidates:vec![Candidate(
			"WorkbenchModule",
			"vs/dead/orphan.ts",
			"High",
		)],
		..Default::default()
	};

	let Plan = DCE::Plan::Fn(&Graph);

	assert!(DCE::Plan::Validate(&Plan).is_ok());

	let mut Tampered = Plan.clone();

	Tampered.Rows[0].Compiled = String::from("vs/dead/orphan.txt");

	assert!(DCE::Plan::Validate(&Tampered).is_err());

	let mut Reordered = Plan.clone();

	Reordered.Rows.push(Reordered.Rows[0].clone());

	Reordered.Candidates = 2;

	assert!(DCE::Plan::Validate(&Reordered).is_err());
}

#[test]
fn documentation_matches_the_generated_contract() {
	let Module_Text = include_str!("../ContributionGraph.rs");

	assert!(Module_Text.contains("Generator::Fact::Read::Fn"));

	assert!(!Module_Text.contains("Build::Contract::Fact::Read::Fn"));

	assert!(Module_Text.contains("Derived::ContributionGraphReport"));

	let Leaf_Text = include_str!("../../../ContributionGraph/Source/Facts.rs");

	assert!(Leaf_Text.contains("Generator::Fact::Read::Fn"));

	assert!(!Leaf_Text.contains("Build::Contract::Fact::Read::Fn"));

	let Generated_Text = include_str!("Generated.rs");

	assert!(
		Generated_Text.contains("`DIGEST`, `COUNTS` and `Counts` type")
	);

	assert!(
		!Generated_Text.contains("row tables, ID constants and gate functions")
	);

	let Render_Text = include_str!("Render.rs");

	assert!(Render_Text.contains("five write-if-changed artifacts"));

	assert!(!Render_Text.contains("six write-if-changed artifacts"));
}
