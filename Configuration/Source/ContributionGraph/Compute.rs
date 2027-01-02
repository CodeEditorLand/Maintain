//! # ContributionGraph::Compute: join facts into the contribution graph
//!
//! ## Contract
//!
//! - `Fn(&InputFacts, &[ProfileRow]) -> Computed`: pure join of the canonical
//!   Rest fact rows, the typed contribution aggregate
//!   (`Store::Upstream::Contribution`) and the compiled profile descriptors
//!   into typed nodes, edges, orphans, prune candidates, per-profile liveness,
//!   gates and findings. No I/O.
//! - `MUST` evaluate every node's `LiveProfiles` from the gate primitives in
//!   `Liveness` (mechanism: shared `Module_Mask`/`Ext_Mask` helpers).
//! - `MUST` treat an orphan as "no static consumer edge", never as proof of
//!   dead runtime code; prune candidates carry `Confidence` (mechanism:
//!   `PruneCandidate`).
//! - Refuses no input at this layer: every row is joined; unresolvable
//!   references become `Orphan` rows and aggregate findings.
//!
//! ## Limits
//!
//! - Runtime `executeCommand` calls and dynamic `setContext` writes are not
//!   edges; command/context orphans are review candidates.

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::ContributionGraph::{Facts::InputFacts, Model::*};

use super::Liveness::{self, ProfileRow};

/// One aggregate finding produced by the pure computation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputedFinding {
	pub Severity: &'static str,

	pub Code: String,

	pub Message: String,

	pub Subject: Option<String>,
}

/// The graph plus its findings.
pub struct Computed {
	pub Graph: Graph,

	pub Findings: Vec<ComputedFinding>,
}

#[derive(Default)]
struct CommandAccum {
	Side: String,

	Modules: BBTreeSet<String>,

	Owners: BBTreeSet<String>,

	MenuRefs: usize,

	KeybindingRefs: usize,

	ActivationRefs: usize,

	ExtensionRefs: usize,
}

fn Module_Mask(
	Module: &str,

	Profiles: &[ProfileRow],

	Modules: &BBTreeMap<String, SourceModule>,
) -> Vec<bool> {
	let Some(Info) = Modules.get(Module) else {
		return vec![false; Profiles.len()];
	};

	Profiles
		.iter()
		.map(|Profile| Liveness::Module_Live(&Info.ReachableIn, Profile))
		.collect()
}

fn Ext_Mask(
	ID: &str,

	Profiles: &[ProfileRow],

	Extensions: &BBTreeMap<String, usize>,

	Masks: &[Vec<bool>],
) -> Vec<bool> {
	Extensions
		.get(ID)
		.map(|Index| Masks[*Index].clone())
		.unwrap_or_else(|| vec![false; Profiles.len()])
}

fn Count(Mask: &[bool]) -> usize { Mask.iter().filter(|Each| **Each).count() }

fn Union(Target: &mut Vec<bool>, Other: &[bool]) {
	for (Index, Value) in Other.iter().enumerate() {
		if let Some(Each) = Target.get_mut(Index) {
			*Each = *Each || *Value;
		}
	}
}

fn Theme_Mask(Mask: &[bool], Profiles: &[ProfileRow]) -> Vec<bool> {
	Mask.iter()
		.zip(Profiles.iter())
		.map(|(Live, Profile)| {
			*Live && Liveness::Workbench_Present(&Profile.Workbench)
		})
		.collect()
}

fn Tokens(Text: &str, Out: &mut BBTreeSet<String>) {
	let mut Current = String::new();

	for Character in Text.chars() {
		if Character.is_ascii_alphanumeric()
			|| Character == '_'
			|| Character == '.'
			|| Character == '-'
		{
			Current.push(Character);
		} else if !Current.is_empty() {
			Out.insert(std::mem::take(&mut Current));
		}
	}

	if !Current.is_empty() {
		Out.insert(Current);
	}
}

struct SourceModule {
	ReachableIn: Vec<String>,

	ImportedBy: Vec<String>,
}

/// Join the canonical inputs into the contribution graph.
pub fn Fn(Facts: &InputFacts, Profiles: &[ProfileRow]) -> Computed {
	let mut Findings: Vec<ComputedFinding> = Vec::new();

	let Extensions: Vec<&::ContributionGraph::Facts::ManifestExtension> =
		Facts.Contributions.Extensions.iter().collect();

	let Extension_IDs: BBTreeSet<String> =
		Extensions.iter().map(|Each| Each.ID.clone()).collect();

	let Extension_Index: BBTreeMap<String, usize> = Extensions
		.iter()
		.enumerate()
		.map(|(Index, Each)| (Each.ID.clone(), Index))
		.collect();

	let Extension_Masks: Vec<Vec<bool>> = Extensions
		.iter()
		.map(|Each| {
			Profiles
				.iter()
				.map(|Profile| {
					Liveness::Extension_Live(Profile, &Each.Main, &Each.Browser)
				})
				.collect()
		})
		.collect();

	let Modules: BBTreeMap<String, SourceModule> = Facts
		.Contributions
		.WorkbenchModules
		.iter()
		.map(|Each| {
			(
				Each.Module.clone(),
				SourceModule {
					ReachableIn: Each.ReachableIn.clone(),
					ImportedBy: Each.ImportedBy.clone(),
				},
			)
		})
		.collect();

	let mut FactRefs: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Edges: BBTreeSet<Edge> = BBTreeSet::new();

	let mut Orphans: Vec<Orphan> = Vec::new();

	let mut Prune: Vec<PruneCandidate> = Vec::new();

	// Commands: source facts plus manifest contributions.
	let mut Command_Accum: BBTreeMap<String, CommandAccum> = BBTreeMap::new();

	let mut Empty_Commands = 0usize;

	for Row in &Facts.Commands {
		if Row.ID.is_empty() {
			Empty_Commands += 1;

			continue;
		}

		let Entry = Command_Accum.entry(Row.ID.clone()).or_default();

		if Entry.Side.is_empty() || Entry.Side == "unknown" {
			Entry.Side = Row.Side.clone();
		}

		if !Row.Module.is_empty() {
			Entry.Modules.insert(Row.Module.clone());

			*FactRefs.entry(Row.Module.clone()).or_insert(0) += 1;
		}
	}

	for Extension in &Extensions {
		for Command in &Extension.Commands {
			if Command.is_empty() {
				continue;
			}

			let Entry = Command_Accum.entry(Command.clone()).or_default();

			Entry.Owners.insert(Extension.ID.clone());

			Entry.ExtensionRefs += 1;

			Edges.insert(Edge {
				From: format!("ext:{}", Extension.ID),
				To: format!("command:{Command}"),
				Kind: String::from("contributes-command"),
			});
		}
	}

	// Menus.
	let mut Menus: Vec<MenuNode> = Vec::new();

	for (Index, Row) in Facts.Menus.iter().enumerate() {
		let Module = Row.Module.clone();

		*FactRefs.entry(Module.clone()).or_insert(0) += 1;

		let ID = format!(
			"menu:{}:{}:{}",
			Module,
			Row.Line.unwrap_or(0),
			Row.Command
		);

		if let Some(Entry) = Command_Accum.get_mut(&Row.Command) {
			Entry.MenuRefs += 1;
		}

		let Mask = Module_Mask(&Module, Profiles, &Modules);

		let CommandKnown = Command_Accum.contains_key(&Row.Command);

		Menus.push(MenuNode {
			ID: ID.clone(),
			Command: Row.Command.clone(),
			Menu: String::new(),
			When: Row.When.clone(),
			Group: Row.Group.clone(),
			Module: Module.clone(),
			Line: Row.Line.unwrap_or(0) as u64,
			Source: String::from("fact"),
			CommandKnown,
			LiveProfiles: Count(&Mask),
			Orphan: !CommandKnown || Count(&Mask) == 0,
		});

		Edges.insert(Edge {
			From: format!("module:{Module}"),
			To: format!("menu:{ID}"),
			Kind: String::from("declares"),
		});

		if CommandKnown {
			Edges.insert(Edge {
				From: format!("menu:{ID}"),
				To: format!("command:{}", Row.Command),
				Kind: String::from("references"),
			});
		}

		let _ = Index;
	}

	for Extension in &Extensions {
		for (Index, Row) in Extension.Menus.iter().enumerate() {
			let ID = format!(
				"menu:{}:{}:{}:{}",
				Extension.ID, Row.Menu, Row.Command, Index
			);

			if let Some(Entry) = Command_Accum.get_mut(&Row.Command) {
				Entry.MenuRefs += 1;
			}

			let Mask = Ext_Mask(
				&Extension.ID,
				Profiles,
				&Extension_Index,
				&Extension_Masks,
			);

			let CommandKnown = Command_Accum.contains_key(&Row.Command);

			Menus.push(MenuNode {
				ID: ID.clone(),
				Command: Row.Command.clone(),
				Menu: Row.Menu.clone(),
				When: Row.When.clone(),
				Group: Row.Group.clone(),
				Module: String::new(),
				Line: 0,
				Source: Extension.ID.clone(),
				CommandKnown,
				LiveProfiles: Count(&Mask),
				Orphan: !CommandKnown || Count(&Mask) == 0,
			});

			Edges.insert(Edge {
				From: format!("ext:{}", Extension.ID),
				To: format!("menu:{ID}"),
				Kind: String::from("contributes-menu"),
			});

			if CommandKnown {
				Edges.insert(Edge {
					From: format!("menu:{ID}"),
					To: format!("command:{}", Row.Command),
					Kind: String::from("references"),
				});
			}
		}
	}

	// Keybindings.
	let mut Keybindings: Vec<KeybindingNode> = Vec::new();

	for Row in &Facts.Keybindings {
		let Module = Row.Module.clone();

		*FactRefs.entry(Module.clone()).or_insert(0) += 1;

		let ID = format!(
			"keybinding:{}:{}:{}:{}",
			Module,
			Row.Line.unwrap_or(0),
			Row.Platform,
			Row.Command
		);

		if let Some(Entry) = Command_Accum.get_mut(&Row.Command) {
			Entry.KeybindingRefs += 1;
		}

		let Mask = Module_Mask(&Module, Profiles, &Modules);

		let CommandKnown = Command_Accum.contains_key(&Row.Command);

		Keybindings.push(KeybindingNode {
			ID: ID.clone(),
			Command: Row.Command.clone(),
			Key: Row.Key.clone(),
			When: Row.When.clone(),
			Platform: Row.Platform.clone(),
			Module: Module.clone(),
			Line: Row.Line.unwrap_or(0) as u64,
			Source: String::from("fact"),
			CommandKnown,
			LiveProfiles: Count(&Mask),
			Orphan: !CommandKnown || Count(&Mask) == 0,
		});

		Edges.insert(Edge {
			From: format!("module:{Module}"),
			To: format!("keybinding:{ID}"),
			Kind: String::from("declares"),
		});

		if CommandKnown {
			Edges.insert(Edge {
				From: format!("keybinding:{ID}"),
				To: format!("command:{}", Row.Command),
				Kind: String::from("references"),
			});
		}
	}

	for Extension in &Extensions {
		for (Index, Row) in Extension.Keybindings.iter().enumerate() {
			let ID = format!(
				"keybinding:{}:{}:{}:{}",
				Extension.ID, Row.Command, Row.Platform, Index
			);

			if let Some(Entry) = Command_Accum.get_mut(&Row.Command) {
				Entry.KeybindingRefs += 1;
			}

			let Mask = Ext_Mask(
				&Extension.ID,
				Profiles,
				&Extension_Index,
				&Extension_Masks,
			);

			let CommandKnown = Command_Accum.contains_key(&Row.Command);

			Keybindings.push(KeybindingNode {
				ID: ID.clone(),
				Command: Row.Command.clone(),
				Key: Row.Key.clone(),
				When: Row.When.clone(),
				Platform: Row.Platform.clone(),
				Module: String::new(),
				Line: 0,
				Source: Extension.ID.clone(),
				CommandKnown,
				LiveProfiles: Count(&Mask),
				Orphan: !CommandKnown || Count(&Mask) == 0,
			});

			Edges.insert(Edge {
				From: format!("ext:{}", Extension.ID),
				To: format!("keybinding:{ID}"),
				Kind: String::from("contributes-keybinding"),
			});

			if CommandKnown {
				Edges.insert(Edge {
					From: format!("keybinding:{ID}"),
					To: format!("command:{}", Row.Command),
					Kind: String::from("references"),
				});
			}
		}
	}

	// Extension points.
	let mut ExtensionPoints: Vec<ExtensionPointNode> = Vec::new();

	for Row in &Facts.ExtensionPoints {
		let Module = Row.Module.clone();

		*FactRefs.entry(Module.clone()).or_insert(0) += 1;

		let Mask = Module_Mask(&Module, Profiles, &Modules);

		ExtensionPoints.push(ExtensionPointNode {
			ID: Row.ID.clone(),
			Owner: Row.Owner.clone(),
			Module: Module.clone(),
			Line: Row.Line.unwrap_or(0) as u64,
			LiveProfiles: Count(&Mask),
			Orphan: Count(&Mask) == 0,
		});

		Edges.insert(Edge {
			From: format!("module:{Module}"),
			To: format!("extensionpoint:{}", Row.ID),
			Kind: String::from("declares"),
		});
	}

	// Configuration keys: merge by key across manifest and source rows.
	struct ConfigurationAccum {
		Type: String,

		Source: String,

		Module: String,

		Line: u64,

		Mask: Vec<bool>,
	}

	let mut Configs: BBTreeMap<String, ConfigurationAccum> = BBTreeMap::new();

	for Extension in &Extensions {
		let Mask = Ext_Mask(
			&Extension.ID,
			Profiles,
			&Extension_Index,
			&Extension_Masks,
		);

		for Row in &Extension.Configurations {
			if Row.Key.is_empty() {
				continue;
			}

			let Entry = Configs.entry(Row.Key.clone()).or_insert_with(|| {
				ConfigurationAccum {
					Type: String::new(),
					Source: Extension.ID.clone(),
					Module: String::new(),
					Line: 0,
					Mask: vec![false; Profiles.len()],
				}
			});

			if Entry.Type.is_empty() {
				Entry.Type = Row.Type.clone();
			}

			if Entry.Source == "source" {
				Entry.Source = Extension.ID.clone();
			}

			Union(&mut Entry.Mask, &Mask);

			Edges.insert(Edge {
				From: format!("ext:{}", Extension.ID),
				To: format!("config:{}", Row.Key),
				Kind: String::from("contributes-configuration"),
			});
		}
	}

	for Row in &Facts.Contributions.ConfigurationKeys {
		if Row.Key.is_empty() {
			continue;
		}

		let Mask = Module_Mask(&Row.Module, Profiles, &Modules);

		let Entry = Configs.entry(Row.Key.clone()).or_insert_with(|| {
			ConfigurationAccum {
				Type: String::new(),
				Source: String::from("source"),
				Module: Row.Module.clone(),
				Line: Row.Line,
				Mask: vec![false; Profiles.len()],
			}
		});

		if Entry.Type.is_empty() {
			Entry.Type = Row.Type.clone();
		}

		if Entry.Source.is_empty() {
			Entry.Source = String::from("source");
		}

		if Entry.Module.is_empty() {
			Entry.Module = Row.Module.clone();

			Entry.Line = Row.Line;
		}

		Union(&mut Entry.Mask, &Mask);

		*FactRefs.entry(Row.Module.clone()).or_insert(0) += 1;

		Edges.insert(Edge {
			From: format!("module:{}", Row.Module),
			To: format!("config:{}", Row.Key),
			Kind: String::from("declares"),
		});
	}

	let Configurations: Vec<ConfigurationNode> = Configs
		.into_iter()
		.map(|(Key, Each)| {
			let Live = Count(&Each.Mask);

			ConfigurationNode {
				Key,
				Type: Each.Type,
				Source: Each.Source,
				Module: Each.Module,
				Line: Each.Line,
				LiveProfiles: Live,
				Orphan: Live == 0,
			}
		})
		.collect();

	// Views and view containers.
	let mut ViewContainers: Vec<ViewContainerNode> = Vec::new();

	let mut Container_IDs: BBTreeSet<String> = BBTreeSet::new();

	for Extension in &Extensions {
		let Mask = Ext_Mask(
			&Extension.ID,
			Profiles,
			&Extension_Index,
			&Extension_Masks,
		);

		for Row in &Extension.ViewContainers {
			if Row.ID.is_empty() {
				continue;
			}

			Container_IDs.insert(Row.ID.clone());

			let Live = Count(&Mask);

			ViewContainers.push(ViewContainerNode {
				ID: Row.ID.clone(),
				Location: Row.Location.clone(),
				Title: Row.Title.clone(),
				Source: Extension.ID.clone(),
				Module: String::new(),
				Line: 0,
				LiveProfiles: Live,
				Orphan: Live == 0,
			});

			Edges.insert(Edge {
				From: format!("ext:{}", Extension.ID),
				To: format!("container:{}", Row.ID),
				Kind: String::from("contributes-view-container"),
			});
		}
	}

	for Row in &Facts.Contributions.ViewContainers {
		if Row.ID.is_empty() {
			continue;
		}

		Container_IDs.insert(Row.ID.clone());

		let Mask = Module_Mask(&Row.Module, Profiles, &Modules);

		ViewContainers.push(ViewContainerNode {
			ID: Row.ID.clone(),
			Location: String::new(),
			Title: String::new(),
			Source: String::from("source"),
			Module: Row.Module.clone(),
			Line: Row.Line,
			LiveProfiles: Count(&Mask),
			Orphan: Count(&Mask) == 0,
		});

		*FactRefs.entry(Row.Module.clone()).or_insert(0) += 1;

		Edges.insert(Edge {
			From: format!("module:{}", Row.Module),
			To: format!("container:{}", Row.ID),
			Kind: String::from("declares"),
		});
	}

	let mut Views: Vec<ViewNode> = Vec::new();

	for Extension in &Extensions {
		let Mask = Ext_Mask(
			&Extension.ID,
			Profiles,
			&Extension_Index,
			&Extension_Masks,
		);

		for Row in &Extension.Views {
			if Row.ID.is_empty() {
				continue;
			}

			let Live = Count(&Mask);

			let Known = Container_IDs.contains(&Row.Container);

			Views.push(ViewNode {
				ID: Row.ID.clone(),
				Container: Row.Container.clone(),
				Name: Row.Name.clone(),
				When: Row.When.clone(),
				Source: Extension.ID.clone(),
				Module: String::new(),
				Line: 0,
				ContainerKnown: Known,
				LiveProfiles: Live,
				Orphan: Live == 0 || (!Row.Container.is_empty() && !Known),
			});

			Edges.insert(Edge {
				From: format!("ext:{}", Extension.ID),
				To: format!("view:{}", Row.ID),
				Kind: String::from("contributes-view"),
			});

			if Known {
				Edges.insert(Edge {
					From: format!("view:{}", Row.ID),
					To: format!("container:{}", Row.Container),
					Kind: String::from("in-container"),
				});
			}
		}
	}

	for Row in &Facts.Contributions.Views {
		if Row.ID.is_empty() {
			continue;
		}

		let Mask = Module_Mask(&Row.Module, Profiles, &Modules);

		let Live = Count(&Mask);

		Views.push(ViewNode {
			ID: Row.ID.clone(),
			Container: String::new(),
			Name: String::new(),
			When: String::new(),
			Source: String::from("source"),
			Module: Row.Module.clone(),
			Line: Row.Line,
			ContainerKnown: false,
			LiveProfiles: Live,
			Orphan: Live == 0,
		});

		*FactRefs.entry(Row.Module.clone()).or_insert(0) += 1;

		Edges.insert(Edge {
			From: format!("module:{}", Row.Module),
			To: format!("view:{}", Row.ID),
			Kind: String::from("declares"),
		});
	}

	// Context keys and their `when` token consumers.
	let mut When_Tokens: BBTreeSet<String> = BBTreeSet::new();

	for Row in &Facts.Menus {
		Tokens(&Row.When, &mut When_Tokens);
	}

	for Row in &Facts.Keybindings {
		Tokens(&Row.When, &mut When_Tokens);
	}

	for Extension in &Extensions {
		for Row in &Extension.Views {
			Tokens(&Row.When, &mut When_Tokens);
		}
	}

	let mut ContextKeys: Vec<ContextKeyNode> = Vec::new();

	for Row in &Facts.Contributions.ContextKeys {
		if Row.ID.is_empty() {
			continue;
		}

		let Mask = Module_Mask(&Row.Module, Profiles, &Modules);

		let Referenced = When_Tokens.contains(&Row.ID)
			|| When_Tokens.iter().any(|Token| {
				Token
					.strip_prefix(Row.ID.as_str())
					.map(|Rest| Rest.starts_with('.'))
					.unwrap_or(false)
			})
			|| Row.References > 1;

		let Live = Count(&Mask);

		ContextKeys.push(ContextKeyNode {
			ID: Row.ID.clone(),
			Module: Row.Module.clone(),
			Line: Row.Line,
			Referenced,
			References: Row.References,
			LiveProfiles: Live,
			Orphan: !Referenced || Live == 0,
		});

		*FactRefs.entry(Row.Module.clone()).or_insert(0) += 1;

		Edges.insert(Edge {
			From: format!("module:{}", Row.Module),
			To: format!("context:{}", Row.ID),
			Kind: String::from("declares"),
		});
	}

	// API proposals and their enabling extensions.
	let mut APIProposals: Vec<APIProposalNode> = Vec::new();

	for Row in &Facts.Contributions.APIProposals {
		if Row.ID.is_empty() {
			continue;
		}

		let mut Enabled: Vec<String> = Vec::new();

		let mut Mask = vec![false; Profiles.len()];

		for Extension in &Extensions {
			if Extension.EnabledAPIProposals.iter().any(|Each| Each == &Row.ID)
			{
				Enabled.push(Extension.ID.clone());

				Union(
					&mut Mask,
					&Ext_Mask(
						&Extension.ID,
						Profiles,
						&Extension_Index,
						&Extension_Masks,
					),
				);

				Edges.insert(Edge {
					From: format!("ext:{}", Extension.ID),
					To: format!("proposal:{}", Row.ID),
					Kind: String::from("enables-proposal"),
				});
			}
		}

		Enabled.sort();

		let Live = Count(&Mask);

		APIProposals.push(APIProposalNode {
			ID: Row.ID.clone(),
			Proposal: Row.Proposal.clone(),
			EnabledBy: Enabled.clone(),
			LiveProfiles: Live,
			Orphan: Enabled.is_empty() || Live == 0,
		});
	}

	// Activation events: Rest normalizes declared and implicit events once
	// (`NormalizedActivationEvents`, mirroring upstream
	// `ImplicitActivationEvents`); the graph consumes that typed list instead
	// of re-deriving generators from the contribution projections.
	let mut Activations: BBTreeMap<(String, String), bool> = BBTreeMap::new();

	for Extension in &Extensions {
		for Event in &Extension.NormalizedActivationEvents {
			if Event.is_empty() {
				continue;
			}

			let Declared = Extension.ActivationEvents.iter().any(|Each| {
				Each.as_str() == Event.as_str()
					|| (Each.as_str() == "onUri" && Event.starts_with("onUri:"))
			});

			Activations.insert((Extension.ID.clone(), Event.clone()), Declared);
		}
	}

	let mut ActivationEvents: Vec<ActivationEventNode> = Vec::new();

	for ((Extension, Event), Declared) in &Activations {
		let Mask =
			Ext_Mask(Extension, Profiles, &Extension_Index, &Extension_Masks);

		let ID = format!("activation:{Extension}:{Event}");

		if let Some(Command) = Event.strip_prefix("onCommand:") {
			if let Some(Entry) = Command_Accum.get_mut(Command) {
				Entry.ActivationRefs += 1;
			}

			if Command_Accum.contains_key(Command) {
				Edges.insert(Edge {
					From: ID.clone(),
					To: format!("command:{Command}"),
					Kind: String::from("activates"),
				});
			}
		}

		if let Some(Language) = Event.strip_prefix("onLanguage:") {
			Edges.insert(Edge {
				From: ID.clone(),
				To: format!("language:{Language}"),
				Kind: String::from("activates"),
			});
		}

		if let Some(View) = Event.strip_prefix("onView:") {
			Edges.insert(Edge {
				From: ID.clone(),
				To: format!("view:{View}"),
				Kind: String::from("activates"),
			});
		}

		Edges.insert(Edge {
			From: format!("ext:{Extension}"),
			To: ID.clone(),
			Kind: String::from("declares-activation"),
		});

		let Live = Count(&Mask);

		ActivationEvents.push(ActivationEventNode {
			ID,
			Event: Event.clone(),
			Extension: Extension.clone(),
			Declared: *Declared,
			LiveProfiles: Live,
			Orphan: Live == 0,
		});
	}

	// Extension dependencies and packs.
	let mut ExtensionDependencies: Vec<ExtensionDependencyNode> = Vec::new();

	for Extension in &Extensions {
		let Mask = Ext_Mask(
			&Extension.ID,
			Profiles,
			&Extension_Index,
			&Extension_Masks,
		);

		for (Kind, List) in [
			("Dependency", &Extension.ExtensionDependencies),
			("Pack", &Extension.ExtensionPack),
		] {
			for To in List {
				let ID = format!("dependency:{}:{}:{}", Extension.ID, To, Kind);

				let Resolved = Extension_IDs.contains(To);

				let Live = Count(&Mask);

				ExtensionDependencies.push(ExtensionDependencyNode {
					ID: ID.clone(),
					From: Extension.ID.clone(),
					To: To.clone(),
					Kind: Kind.to_string(),
					Resolved,
					LiveProfiles: Live,
					Orphan: Live == 0,
				});

				if Resolved {
					Edges.insert(Edge {
						From: format!("ext:{}", Extension.ID),
						To: format!("ext:{To}"),
						Kind: format!("depends-{}", Kind.to_ascii_lowercase()),
					});
				}
			}
		}
	}

	// Languages, grammars and themes.
	let mut Languages: Vec<LanguageNode> = Vec::new();

	let mut Language_Accum: BBTreeMap<
		String,
		(BBTreeSet<String>, BBTreeSet<String>, Vec<bool>),
	> = BBTreeMap::new();

	for Extension in &Extensions {
		let Mask = Ext_Mask(
			&Extension.ID,
			Profiles,
			&Extension_Index,
			&Extension_Masks,
		);

		for Row in &Extension.Languages {
			if Row.ID.is_empty() {
				continue;
			}

			let Entry =
				Language_Accum.entry(Row.ID.clone()).or_insert_with(|| {
					(
						BBTreeSet::new(),
						BBTreeSet::new(),
						vec![false; Profiles.len()],
					)
				});

			Entry.0.insert(Extension.ID.clone());

			for FileExtension in &Row.Extensions {
				Entry.1.insert(FileExtension.clone());
			}

			Union(&mut Entry.2, &Mask);

			Edges.insert(Edge {
				From: format!("ext:{}", Extension.ID),
				To: format!("language:{}", Row.ID),
				Kind: String::from("contributes-language"),
			});
		}
	}

	for (ID, (Owners, FileExtensions, Mask)) in Language_Accum {
		let Live = Count(&Mask);

		Languages.push(LanguageNode {
			ID,
			Owners: Owners.into_iter().collect(),
			FileExtensions: FileExtensions.into_iter().collect(),
			LiveProfiles: Live,
			Orphan: Live == 0,
		});
	}

	let mut Grammars: Vec<GrammarNode> = Vec::new();

	let mut Themes: Vec<ThemeNode> = Vec::new();

	for Extension in &Extensions {
		let Mask = Ext_Mask(
			&Extension.ID,
			Profiles,
			&Extension_Index,
			&Extension_Masks,
		);

		let Live = Count(&Mask);

		for (Index, Row) in Extension.Grammars.iter().enumerate() {
			let Key = if !Row.ScopeName.is_empty() {
				Row.ScopeName.clone()
			} else if !Row.Language.is_empty() {
				Row.Language.clone()
			} else {
				Row.Path.clone()
			};

			let ID = format!("grammar:{}:{}:{}", Extension.ID, Key, Index);

			Grammars.push(GrammarNode {
				ID: ID.clone(),
				Language: Row.Language.clone(),
				ScopeName: Row.ScopeName.clone(),
				Path: Row.Path.clone(),
				Owner: Extension.ID.clone(),
				LiveProfiles: Live,
				Orphan: Live == 0,
			});

			Edges.insert(Edge {
				From: format!("ext:{}", Extension.ID),
				To: format!("grammar:{ID}"),
				Kind: String::from("contributes-grammar"),
			});

			if !Row.Language.is_empty() {
				Edges.insert(Edge {
					From: format!("grammar:{ID}"),
					To: format!("language:{}", Row.Language),
					Kind: String::from("grammar-for-language"),
				});
			}
		}

		let Theme_Live = Count(&Theme_Mask(&Mask, Profiles));

		for (Index, Row) in Extension.Themes.iter().enumerate() {
			let Label = if Row.ID.is_empty() {
				format!("{}", Index)
			} else {
				Row.ID.clone()
			};

			let ID = format!("theme:{}:{}:{}", Extension.ID, Row.Kind, Label);

			Themes.push(ThemeNode {
				ID: ID.clone(),
				Kind: Row.Kind.clone(),
				Label: Row.Label.clone(),
				UITheme: Row.UITheme.clone(),
				Path: Row.Path.clone(),
				Owner: Extension.ID.clone(),
				LiveProfiles: Theme_Live,
				Orphan: Theme_Live == 0,
			});

			Edges.insert(Edge {
				From: format!("ext:{}", Extension.ID),
				To: format!("theme:{ID}"),
				Kind: String::from("contributes-theme"),
			});
		}
	}

	// Extensions.
	let Extensions_Nodes: Vec<ExtensionNode> = Extensions
		.iter()
		.enumerate()
		.map(|(Index, Each)| {
			ExtensionNode {
				ID: Each.ID.clone(),
				Directory: Each.Directory.clone(),
				Version: Each.Version.clone(),
				Main: Each.Main.clone(),
				Browser: Each.Browser.clone(),
				LiveProfiles: Count(&Extension_Masks[Index]),
			}
		})
		.collect();

	// Commands: finalize after all reference kinds are counted.
	let mut Commands: Vec<CommandNode> = Vec::new();

	for (ID, Each) in &Command_Accum {
		let mut Mask = vec![false; Profiles.len()];

		for Module in &Each.Modules {
			Union(&mut Mask, &Module_Mask(Module, Profiles, &Modules));
		}

		if Each.Modules.is_empty() {
			for (Index, Profile) in Profiles.iter().enumerate() {
				Mask[Index] = Liveness::Side_Live(&Each.Side, Profile);
			}
		}

		let Live = Count(&Mask);

		let Orphan = Each.MenuRefs == 0
			&& Each.KeybindingRefs == 0
			&& Each.ActivationRefs == 0
			&& Each.Owners.is_empty()
			&& Each.ExtensionRefs == 0;

		for Module in &Each.Modules {
			Edges.insert(Edge {
				From: format!("module:{Module}"),
				To: format!("command:{ID}"),
				Kind: String::from("declares"),
			});
		}

		Commands.push(CommandNode {
			ID: ID.clone(),
			Side: Each.Side.clone(),
			Owners: Each.Owners.iter().cloned().collect(),
			Modules: Each.Modules.iter().cloned().collect(),
			MenuRefs: Each.MenuRefs,
			KeybindingRefs: Each.KeybindingRefs,
			ActivationRefs: Each.ActivationRefs,
			ExtensionRefs: Each.ExtensionRefs,
			LiveProfiles: Live,
			Orphan,
		});
	}

	// Workbench modules: reachable graph plus fact modules that fell out of it.
	let mut All_Modules: BBTreeMap<String, ModuleNode> = BBTreeMap::new();

	for (Module, Info) in &Modules {
		let Mask: Vec<bool> = Profiles
			.iter()
			.map(|Profile| Liveness::Module_Live(&Info.ReachableIn, Profile))
			.collect();

		let Live = Count(&Mask);

		let Refs = *FactRefs.get(Module).unwrap_or(&0);

		All_Modules.insert(
			Module.clone(),
			ModuleNode {
				Module: Module.clone(),
				ReachableIn: Info.ReachableIn.clone(),
				ImportedBy: Info.ImportedBy.clone(),
				FactRefs: Refs,
				LiveProfiles: Live,
				Orphan: Refs > 0 && Live == 0,
			},
		);
	}

	for (Module, Refs) in &FactRefs {
		if *Refs == 0 || All_Modules.contains_key(Module) {
			continue;
		}

		All_Modules.insert(
			Module.clone(),
			ModuleNode {
				Module: Module.clone(),
				ReachableIn: Vec::new(),
				ImportedBy: Vec::new(),
				FactRefs: *Refs,
				LiveProfiles: 0,
				Orphan: true,
			},
		);
	}

	for Module in All_Modules.values() {
		if !Module.Orphan && Module.FactRefs > 0 {
			for Importer in &Module.ImportedBy {
				Edges.insert(Edge {
					From: format!("module:{Importer}"),
					To: format!("module:{}", Module.Module),
					Kind: String::from("imports"),
				});
			}
		}
	}

	let WorkbenchModules: Vec<ModuleNode> = All_Modules.into_values().collect();

	// Sort every table deterministically.
	Menus.sort_by(|A, B| A.ID.cmp(&B.ID));

	Keybindings.sort_by(|A, B| A.ID.cmp(&B.ID));

	ExtensionPoints.sort_by(|A, B| A.ID.cmp(&B.ID));

	Views.sort_by(|A, B| A.ID.cmp(&B.ID).then(A.Source.cmp(&B.Source)));

	ViewContainers
		.sort_by(|A, B| A.ID.cmp(&B.ID).then(A.Source.cmp(&B.Source)));

	ContextKeys.sort_by(|A, B| A.ID.cmp(&B.ID));

	APIProposals.sort_by(|A, B| A.ID.cmp(&B.ID));

	ActivationEvents.sort_by(|A, B| A.ID.cmp(&B.ID));

	ExtensionDependencies.sort_by(|A, B| A.ID.cmp(&B.ID));

	Grammars.sort_by(|A, B| A.ID.cmp(&B.ID));

	Themes.sort_by(|A, B| A.ID.cmp(&B.ID));

	// Orphans and prune candidates.
	for Row in &Commands {
		if Row.Orphan {
			Orphans.push(Orphan {
				Kind: String::from("Command"),
				ID: Row.ID.clone(),
				Reason: String::from(
					"no menu, keybinding, activation or extension contribution edge",
				),
			});

			Prune.push(PruneCandidate {
				Kind: String::from("Command"),
				ID: Row.ID.clone(),
				Reason: String::from(
					"no static consumer; runtime executeCommand may still reference it",
				),
				Confidence: String::from("Review"),
			});
		}
	}

	for Row in &Menus {
		if !Row.CommandKnown {
			Orphans.push(Orphan {
				Kind: String::from("Menu"),
				ID: Row.ID.clone(),
				Reason: format!(
					"command `{}` has no registration in the graph",
					Row.Command
				),
			});
		} else if Row.Orphan {
			Orphans.push(Orphan {
				Kind: String::from("Menu"),
				ID: Row.ID.clone(),
				Reason: String::from("not live in any profile"),
			});
		}
	}

	for Row in &Keybindings {
		if !Row.CommandKnown {
			Orphans.push(Orphan {
				Kind: String::from("Keybinding"),
				ID: Row.ID.clone(),
				Reason: format!(
					"command `{}` has no registration in the graph",
					Row.Command
				),
			});
		} else if Row.Orphan {
			Orphans.push(Orphan {
				Kind: String::from("Keybinding"),
				ID: Row.ID.clone(),
				Reason: String::from("not live in any profile"),
			});
		}
	}

	for Row in &ExtensionPoints {
		if Row.Orphan {
			Orphans.push(Orphan {
				Kind: String::from("ExtensionPoint"),
				ID: Row.ID.clone(),
				Reason: String::from(
					"declaring module not reachable in any profile",
				),
			});
		}
	}

	for Row in &Configurations {
		if Row.Orphan {
			Orphans.push(Orphan {
				Kind: String::from("Configuration"),
				ID: Row.Key.clone(),
				Reason: String::from("not live in any profile"),
			});
		}
	}

	for Row in &Views {
		if !Row.Container.is_empty() && !Row.ContainerKnown {
			Orphans.push(Orphan {
				Kind: String::from("View"),
				ID: Row.ID.clone(),
				Reason: format!(
					"container `{}` has no registration in the graph",
					Row.Container
				),
			});

			Prune.push(PruneCandidate {
				Kind: String::from("View"),
				ID: Row.ID.clone(),
				Reason: String::from(
					"container unresolved; confirm before pruning",
				),
				Confidence: String::from("Review"),
			});
		} else if Row.Orphan {
			Orphans.push(Orphan {
				Kind: String::from("View"),
				ID: Row.ID.clone(),
				Reason: String::from("not live in any profile"),
			});
		}
	}

	for Row in &ViewContainers {
		if Row.Orphan {
			Orphans.push(Orphan {
				Kind: String::from("ViewContainer"),
				ID: Row.ID.clone(),
				Reason: String::from("not live in any profile"),
			});
		}
	}

	for Row in &ContextKeys {
		if !Row.Referenced {
			Orphans.push(Orphan {
				Kind: String::from("ContextKey"),
				ID: Row.ID.clone(),
				Reason: String::from(
					"no `when` expression in the graph references it",
				),
			});

			Prune.push(PruneCandidate {
				Kind:String::from("ContextKey"),
				ID:Row.ID.clone(),
				Reason:String::from("not referenced by any menu/keybinding/view `when`; runtime code reads may exist"),
				Confidence:String::from("Review"),
			});
		} else if Row.Orphan {
			Orphans.push(Orphan {
				Kind: String::from("ContextKey"),
				ID: Row.ID.clone(),
				Reason: String::from("not live in any profile"),
			});
		}
	}

	for Row in &APIProposals {
		if Row.EnabledBy.is_empty() {
			Orphans.push(Orphan {
				Kind: String::from("APIProposal"),
				ID: Row.ID.clone(),
				Reason: String::from("no built-in extension enables it"),
			});

			Prune.push(PruneCandidate {
				Kind: String::from("APIProposal"),
				ID: Row.ID.clone(),
				Reason: String::from(
					"no built-in enabler; external extensions may still consume the proposal",
				),
				Confidence: String::from("Review"),
			});
		} else if Row.Orphan {
			Orphans.push(Orphan {
				Kind: String::from("APIProposal"),
				ID: Row.ID.clone(),
				Reason: String::from(
					"no enabling extension is live in any profile",
				),
			});
		}
	}

	for Row in &ActivationEvents {
		if Row.Orphan {
			Orphans.push(Orphan {
				Kind: String::from("ActivationEvent"),
				ID: Row.ID.clone(),
				Reason: String::from(
					"owning extension is not live in any profile",
				),
			});
		}
	}

	for Row in &ExtensionDependencies {
		if Row.Orphan {
			Orphans.push(Orphan {
				Kind: String::from("ExtensionDependency"),
				ID: Row.ID.clone(),
				Reason: String::from(
					"owning extension is not live in any profile",
				),
			});
		}
	}

	for Row in &Languages {
		if Row.Orphan {
			Orphans.push(Orphan {
				Kind: String::from("Language"),
				ID: Row.ID.clone(),
				Reason: String::from(
					"no owning extension is live in any profile",
				),
			});
		}
	}

	for Row in &Grammars {
		if Row.Orphan {
			Orphans.push(Orphan {
				Kind: String::from("Grammar"),
				ID: Row.ID.clone(),
				Reason: String::from(
					"owning extension is not live in any profile",
				),
			});
		}
	}

	for Row in &Themes {
		if Row.Orphan {
			Orphans.push(Orphan {
				Kind: String::from("Theme"),
				ID: Row.ID.clone(),
				Reason: String::from(
					"no live profile has a workbench renderer",
				),
			});
		}
	}

	for Row in &WorkbenchModules {
		if Row.Orphan {
			Orphans.push(Orphan {
				Kind: String::from("WorkbenchModule"),
				ID: Row.Module.clone(),
				Reason: format!(
					"{} fact row(s) reference it but no workbench entry reaches it",
					Row.FactRefs
				),
			});

			Prune.push(PruneCandidate {
				Kind:String::from("WorkbenchModule"),
				ID:Row.Module.clone(),
				Reason:String::from("not reachable from common/desktop/web workbench entries while facts reference it"),
				Confidence:String::from("High"),
			});
		}
	}

	// Aggregate findings.
	if Empty_Commands > 0 {
		Findings.push(ComputedFinding {
			Severity: "Warning",
			Code: String::from("commands-empty-id"),
			Message: format!(
				"{Empty_Commands} command fact row(s) carry an empty id and were skipped"
			),
			Subject: None,
		});
	}

	let Unresolved_Menus =
		Menus.iter().filter(|Each| !Each.CommandKnown).count();

	let Unresolved_Keys =
		Keybindings.iter().filter(|Each| !Each.CommandKnown).count();

	if Unresolved_Menus + Unresolved_Keys > 0 {
		Findings.push(ComputedFinding {
			Severity:"Warning",
			Code:String::from("command-reference-unresolved"),
			Message:format!(
				"{Unresolved_Menus} menu row(s) and {Unresolved_Keys} keybinding row(s) reference a command with no registration in the graph"
			),
			Subject:None,
		});
	}

	let Unreachable = WorkbenchModules
		.iter()
		.filter(|Each| Each.FactRefs > 0 && Each.LiveProfiles == 0)
		.count();

	if Unreachable > 0 {
		Findings.push(ComputedFinding {
			Severity:"Warning",
			Code:String::from("module-unreachable"),
			Message:format!(
				"{Unreachable} module(s) carrying contribution facts are not reachable from any workbench entry"
			),
			Subject:None,
		});
	}

	let Unknown_Containers = Views
		.iter()
		.filter(|Each| !Each.Container.is_empty() && !Each.ContainerKnown)
		.count();

	if Unknown_Containers > 0 {
		Findings.push(ComputedFinding {
			Severity:"Warning",
			Code:String::from("view-container-unresolved"),
			Message:format!(
				"{Unknown_Containers} manifest view(s) name a container with no registration in the graph"
			),
			Subject:None,
		});
	}

	let Unresolved_Deps =
		ExtensionDependencies.iter().filter(|Each| !Each.Resolved).count();

	if Unresolved_Deps > 0 {
		Findings.push(ComputedFinding {
			Severity:"Note",
			Code:String::from("extension-dependency-external"),
			Message:format!(
				"{Unresolved_Deps} extension dependency/pack edge(s) target an extension outside the built-in set"
			),
			Subject:None,
		});
	}

	if Facts.Contributions.Skipped > 0 {
		let Skipped_Names = if Facts.Contributions.SkippedDirectories.is_empty()
		{
			String::new()
		} else {
			format!(": {}", Facts.Contributions.SkippedDirectories.join(", "))
		};

		Findings.push(ComputedFinding {
			Severity:"Warning",
			Code:String::from("manifest-skipped"),
			Message:format!(
				"{} built-in extension directory/directories carry no readable package.json manifest{Skipped_Names}",

				Facts.Contributions.Skipped,
			),
			Subject:None,
		});
	}

	// Per-profile liveness counts, evaluated from the same gates.
	let mut Profile_Liveness: Vec<ProfileLiveness> = Vec::new();

	for (Profile_Index, Profile) in Profiles.iter().enumerate() {
		let Module_For = |Module: &str| -> bool {
			Modules
				.get(Module)
				.map(|Info| Liveness::Module_Live(&Info.ReachableIn, Profile))
				.unwrap_or(false)
		};

		let Ext_For = |ID: &str| -> bool {
			Extension_Index
				.get(ID)
				.map(|Index| Extension_Masks[*Index][Profile_Index])
				.unwrap_or(false)
		};

		let mut Row = ProfileLiveness {
			Profile: Profile.Name.clone(),

			Shell: Profile.Shell.clone(),

			Workbench: Profile.Workbench.clone(),

			ExtensionHost: Profile.ExtensionHost.clone(),

			Product: Profile.Product.clone(),

			Variant: Profile.Variant.clone(),

			Features: Profile.Features.clone(),

			ReachableSides: Profile.ReachableSides.clone(),

			LiveEntries: Profile.LiveEntries.clone(),
			..Default::default()
		};

		Row.LiveCommands = Commands
			.iter()
			.filter(|Each| {
				if !Each.Modules.is_empty() {
					Each.Modules.iter().any(|Module| Module_For(Module))
				} else {
					Liveness::Side_Live(&Each.Side, Profile)
				}
			})
			.count();

		Row.LiveMenus = Menus
			.iter()
			.filter(|Each| {
				if Each.Source == "fact" {
					Module_For(&Each.Module)
				} else {
					Ext_For(&Each.Source)
				}
			})
			.count();

		Row.LiveKeybindings = Keybindings
			.iter()
			.filter(|Each| {
				if Each.Source == "fact" {
					Module_For(&Each.Module)
				} else {
					Ext_For(&Each.Source)
				}
			})
			.count();

		Row.LiveExtensionPoints = ExtensionPoints
			.iter()
			.filter(|Each| Module_For(&Each.Module))
			.count();

		Row.LiveConfigurations = Configurations
			.iter()
			.filter(|Each| {
				if Each.Source == "source" {
					Module_For(&Each.Module)
				} else {
					Ext_For(&Each.Source)
				}
			})
			.count();

		Row.LiveViews = Views
			.iter()
			.filter(|Each| {
				if Each.Source == "source" {
					Module_For(&Each.Module)
				} else {
					Ext_For(&Each.Source)
				}
			})
			.count();

		Row.LiveViewContainers = ViewContainers
			.iter()
			.filter(|Each| {
				if Each.Source == "source" {
					Module_For(&Each.Module)
				} else {
					Ext_For(&Each.Source)
				}
			})
			.count();

		Row.LiveContextKeys =
			ContextKeys.iter().filter(|Each| Module_For(&Each.Module)).count();

		Row.LiveAPIProposals = APIProposals
			.iter()
			.filter(|Each| Each.EnabledBy.iter().any(|ID| Ext_For(ID)))
			.count();

		Row.LiveActivationEvents = ActivationEvents
			.iter()
			.filter(|Each| Ext_For(&Each.Extension))
			.count();

		Row.LiveExtensionDependencies = ExtensionDependencies
			.iter()
			.filter(|Each| Ext_For(&Each.From))
			.count();

		Row.LiveLanguages = Languages
			.iter()
			.filter(|Each| Each.Owners.iter().any(|ID| Ext_For(ID)))
			.count();

		Row.LiveGrammars =
			Grammars.iter().filter(|Each| Ext_For(&Each.Owner)).count();

		Row.LiveThemes = Themes
			.iter()
			.filter(|Each| {
				Ext_For(&Each.Owner)
					&& Liveness::Workbench_Present(&Profile.Workbench)
			})
			.count();

		Row.LiveExtensions =
			Extensions_Nodes.iter().filter(|Each| Ext_For(&Each.ID)).count();

		Row.LiveModules = WorkbenchModules
			.iter()
			.filter(|Each| Liveness::Module_Live(&Each.ReachableIn, Profile))
			.count();

		Profile_Liveness.push(Row);
	}

	let mut Counts = Counts::default();

	Counts.Commands = Commands.len();

	Counts.Menus = Menus.len();

	Counts.Keybindings = Keybindings.len();

	Counts.ExtensionPoints = ExtensionPoints.len();

	Counts.Configurations = Configurations.len();

	Counts.Views = Views.len();

	Counts.ViewContainers = ViewContainers.len();

	Counts.ContextKeys = ContextKeys.len();

	Counts.APIProposals = APIProposals.len();

	Counts.ActivationEvents = ActivationEvents.len();

	Counts.ExtensionDependencies = ExtensionDependencies.len();

	Counts.Languages = Languages.len();

	Counts.Grammars = Grammars.len();

	Counts.Themes = Themes.len();

	Counts.Extensions = Extensions_Nodes.len();

	Counts.WorkbenchModules = WorkbenchModules.len();

	Counts.Edges = Edges.len();

	Counts.Orphans = Orphans.len();

	Counts.PruneCandidates = Prune.len();

	Counts.Profiles = Profiles.len();

	Orphans.sort_by(|A, B| A.Kind.cmp(&B.Kind).then(A.ID.cmp(&B.ID)));

	Prune.sort_by(|A, B| A.Kind.cmp(&B.Kind).then(A.ID.cmp(&B.ID)));

	let Graph_Findings: Vec<GraphFinding> = Findings
		.iter()
		.map(|Each| {
			GraphFinding {
				Severity: Each.Severity.to_string(),
				Code: Each.Code.clone(),
				Message: Each.Message.clone(),
				Subject: Each.Subject.clone(),
			}
		})
		.collect();

	let mut Graph = Graph {
		Schema: String::from("Land.ContributionGraph/1"),

		Digest: String::new(),

		Counts,

		Commands,

		Menus,

		Keybindings,

		ExtensionPoints,

		Configurations,

		Views,

		ViewContainers,

		ContextKeys,

		APIProposals,

		ActivationEvents,

		ExtensionDependencies,

		Languages,

		Grammars,

		Themes,

		Extensions: Extensions_Nodes,

		WorkbenchModules,

		Edges: Edges.into_iter().collect(),

		Orphans,

		PruneCandidates: Prune,

		Liveness: Profile_Liveness,

		Gates: Liveness::Gates(),

		Findings: Graph_Findings,

		Inputs: Facts.Inputs.clone(),
	};

	Graph.Digest = Digest_Of(&Graph);

	Computed { Graph, Findings }
}

/// SHA-256 of the canonical JSON with `Digest` cleared.
pub fn Digest_Of(Graph: &Graph) -> String {
	let mut Copy = Graph.clone();

	Copy.Digest.clear();

	match serde_json::to_string(&Copy) {
		Ok(Text) => Hosted::Digest::Bytes::Fn(Text.as_bytes()),

		Err(_) => String::new(),
	}
}
