//! # ContributionGraph::Render: typed Rust/TypeScript projections and receipts
//!
//! ## Contract
//!
//! - `Artifacts(&Input, &Graph) -> Vec<Artifact>`: five deterministic
//!   write-if-changed artifacts:
//!   `Element/Maintain/Configuration/Generated/ContributionGraph.rs` (typed row
//!   tables, ID constants, profile gates),
//!   `Element/Maintain/Configuration/Generated/ContributionGraph.ts` (typed
//!   readonly tables and gate functions),
//!   `Element/Maintain/Configuration/Generated/ContributionGraphLiveness.ts`
//!   (compact per-profile liveness: profiles, gates, digest and counts only,
//!   consumable without importing the full row tables),
//!   `Element/Rest/Configuration/Generated/ContributionLiveness.rs` (the typed
//!   High workbench-module liveness table compiled into Rest's opt-in
//!   `Disable::Liveness` guard; see `DCE`) and
//!   `.config/land/generated/contribution-graph/Certificate.json`
//!   (input/output SHA-256 provenance).
//! - `Rows(&Graph) -> Vec<Row::Type>` projects the structured report into
//!   typed `Derived::ContributionGraphReport` rows; `Publish_To` /
//!   `Publish` store them in `Target/Knowledge.redb`. No JSON report is
//!   emitted.
//! - `MUST` emit identical text for identical `Graph` values; tables are
//!   already sorted by `Compute` (mechanism: deterministic rendering).
//! - Refuses nothing: an empty table renders `&[]` / `[]`; a serialization
//!   failure yields an empty JSON string rather than a panic.
//!
//! ## Limits
//!
//! - The Rust projection is data + gate functions; it does not embed the
//!   free-form report.
//! - Output hashes in the certificate cover the sibling generated artifacts
//!   (Rust, TypeScript, compact liveness TypeScript and Rest liveness table),
//!   not the certificate itself (no self-reference).

use std::{collections::BTreeSet, fmt::Write as _};

use super::{Derive::Input, Model::*};

/// Domain id recorded in the certificate.
pub const Domain_ID:&str = "Maintain.ContributionGraph";

/// Domain semantic version recorded in the certificate.
pub const Domain_Version:&str = "contribution-graph/1";

/// Generated Rust projection path, relative to the Land root.
pub const Rust_Path:&str =
	"Element/Maintain/Configuration/Generated/ContributionGraph.rs";

/// Generated TypeScript projection path, relative to the Land root.
pub const TypeScript_Path:&str =
	"Element/Maintain/Configuration/Generated/ContributionGraph.ts";

/// Generated compact per-profile liveness TypeScript projection path, relative
/// to the Land root.
pub const Liveness_TypeScript_Path:&str =
	"Element/Maintain/Configuration/Generated/ContributionGraphLiveness.ts";

/// Generated Rest-consumable contribution liveness table path, relative to the
/// Land root.
pub const DCE_Rust_Path:&str =
	"Element/Rest/Configuration/Generated/ContributionLiveness.rs";

/// Generated certificate path, relative to the Land root.
pub const Certificate_Path:&str =
	".config/land/generated/contribution-graph/Certificate.json";

fn Rust_Str(Text:&str) -> String { format!("{:?}", Text) }

fn Ts_Value<T:serde::Serialize>(Value:&T) -> String {
	serde_json::to_string(Value).unwrap_or_else(|_| String::from("null"))
}

fn SHA(Text:&str) -> String { Hosted::Digest::Bytes::Fn(Text.as_bytes()) }

fn Const_Name(ID:&str, Used:&mut BTreeSet<String>) -> String {
	let mut Out = String::new();

	for Character in ID.chars() {
		if Character.is_ascii_alphanumeric() || Character == '_' {
			Out.push(Character);
		} else {
			Out.push('_');
		}
	}

	if Out.is_empty() {
		Out.push('_');
	}

	if Out.as_bytes()[0].is_ascii_digit() {
		Out.insert(0, '_');
	}

	const Keywords:&[&str] = &[
		"as", "async", "await", "break", "const", "continue", "crate", "dyn",
		"else", "enum", "extern", "false", "fn", "for", "if", "impl", "in",
		"let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
		"self", "Self", "static", "struct", "super", "trait", "true", "type",
		"unsafe", "use", "where", "while", "abstract", "become", "box", "do",
		"final", "macro", "override", "priv", "typeof", "unsized", "virtual",
		"yield", "try", "union",
	];

	if Keywords.contains(&Out.as_str()) {
		Out.insert(0, '_');
	}

	let Base = Out.clone();

	let mut Suffix = 2usize;

	while !Used.insert(Out.to_ascii_lowercase()) {
		Out = format!("{Base}_{Suffix}");

		Suffix += 1;
	}

	Out
}

fn IDs_Module(Name:&str, Rows:&[(String, String)]) -> String {
	let mut Out = format!("pub mod {Name} {{\n");

	let mut Used:BTreeSet<String> = BTreeSet::new();

	for (ID, Value) in Rows {
		let Const = Const_Name(ID, &mut Used);

		Out.push_str(&format!(
			"\tpub const {Const}:&str = {};\n",
			Rust_Str(Value)
		));
	}

	Out.push_str("}\n\n");

	Out
}

/// Render the generated Rust projection.
pub fn Rust(Graph:&Graph) -> String {
	let mut Counts = String::new();

	let Each = &Graph.Counts;

	let _ = writeln!(Counts, "\tCommands:{},", Each.Commands);

	let _ = writeln!(Counts, "\tMenus:{},", Each.Menus);

	let _ = writeln!(Counts, "\tKeybindings:{},", Each.Keybindings);

	let _ = writeln!(Counts, "\tExtensionPoints:{},", Each.ExtensionPoints);

	let _ = writeln!(Counts, "\tConfigurations:{},", Each.Configurations);

	let _ = writeln!(Counts, "\tViews:{},", Each.Views);

	let _ = writeln!(Counts, "\tViewContainers:{},", Each.ViewContainers);

	let _ = writeln!(Counts, "\tContextKeys:{},", Each.ContextKeys);

	let _ = writeln!(Counts, "\tAPIProposals:{},", Each.APIProposals);

	let _ = writeln!(Counts, "\tActivationEvents:{},", Each.ActivationEvents);

	let _ = writeln!(
		Counts,
		"\tExtensionDependencies:{},",
		Each.ExtensionDependencies
	);

	let _ = writeln!(Counts, "\tLanguages:{},", Each.Languages);

	let _ = writeln!(Counts, "\tGrammars:{},", Each.Grammars);

	let _ = writeln!(Counts, "\tThemes:{},", Each.Themes);

	let _ = writeln!(Counts, "\tExtensions:{},", Each.Extensions);

	let _ = writeln!(Counts, "\tWorkbenchModules:{},", Each.WorkbenchModules);

	let _ = writeln!(Counts, "\tEdges:{},", Each.Edges);

	let _ = writeln!(Counts, "\tOrphans:{},", Each.Orphans);

	let _ = writeln!(Counts, "\tPruneCandidates:{},", Each.PruneCandidates);

	let _ = writeln!(Counts, "\tProfiles:{},", Each.Profiles);

	let mut Commands = String::new();

	for Row in &Graph.Commands {
		let _ = writeln!(
			Commands,
			"\tCommandRow {{ ID:{}, Side:{}, Modules:{}, Owners:{}, MenuRefs:{}, KeybindingRefs:{}, ActivationRefs:{}, LiveProfiles:{}, Orphan:{} }},",
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Side),
			Rust_Str(&Row.Modules.join(",")),
			Rust_Str(&Row.Owners.join(",")),
			Row.MenuRefs,
			Row.KeybindingRefs,
			Row.ActivationRefs,
			Row.LiveProfiles,
			Row.Orphan
		);
	}

	let mut Menus = String::new();

	for Row in &Graph.Menus {
		let _ = writeln!(
			Menus,
			"\tMenuRow {{ ID:{}, Command:{}, Menu:{}, When:{}, Group:{}, Module:{}, Source:{}, CommandKnown:{}, LiveProfiles:{}, Orphan:{} }},",
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Command),
			Rust_Str(&Row.Menu),
			Rust_Str(&Row.When),
			Rust_Str(&Row.Group),
			Rust_Str(&Row.Module),
			Rust_Str(&Row.Source),
			Row.CommandKnown,
			Row.LiveProfiles,
			Row.Orphan
		);
	}

	let mut Keybindings = String::new();

	for Row in &Graph.Keybindings {
		let _ = writeln!(
			Keybindings,
			"\tKeybindingRow {{ ID:{}, Command:{}, Key:{}, When:{}, Platform:{}, Module:{}, Source:{}, CommandKnown:{}, LiveProfiles:{}, Orphan:{} }},",
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Command),
			Rust_Str(&Row.Key),
			Rust_Str(&Row.When),
			Rust_Str(&Row.Platform),
			Rust_Str(&Row.Module),
			Rust_Str(&Row.Source),
			Row.CommandKnown,
			Row.LiveProfiles,
			Row.Orphan
		);
	}

	let mut Extension_Points = String::new();

	for Row in &Graph.ExtensionPoints {
		let _ = writeln!(
			Extension_Points,
			"\tExtensionPointRow {{ ID:{}, Owner:{}, Module:{}, LiveProfiles:{}, Orphan:{} }},",
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Owner),
			Rust_Str(&Row.Module),
			Row.LiveProfiles,
			Row.Orphan
		);
	}

	let mut Configurations = String::new();

	for Row in &Graph.Configurations {
		let _ = writeln!(
			Configurations,
			"\tConfigurationRow {{ Key:{}, Type:{}, Source:{}, Module:{}, LiveProfiles:{}, Orphan:{} }},",
			Rust_Str(&Row.Key),
			Rust_Str(&Row.Type),
			Rust_Str(&Row.Source),
			Rust_Str(&Row.Module),
			Row.LiveProfiles,
			Row.Orphan
		);
	}

	let mut Views = String::new();

	for Row in &Graph.Views {
		let _ = writeln!(
			Views,
			"\tViewRow {{ ID:{}, Container:{}, Name:{}, When:{}, Source:{}, Module:{}, ContainerKnown:{}, LiveProfiles:{}, Orphan:{} }},",
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Container),
			Rust_Str(&Row.Name),
			Rust_Str(&Row.When),
			Rust_Str(&Row.Source),
			Rust_Str(&Row.Module),
			Row.ContainerKnown,
			Row.LiveProfiles,
			Row.Orphan
		);
	}

	let mut View_Containers = String::new();

	for Row in &Graph.ViewContainers {
		let _ = writeln!(
			View_Containers,
			"\tViewContainerRow {{ ID:{}, Location:{}, Title:{}, Source:{}, Module:{}, LiveProfiles:{}, Orphan:{} }},",
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Location),
			Rust_Str(&Row.Title),
			Rust_Str(&Row.Source),
			Rust_Str(&Row.Module),
			Row.LiveProfiles,
			Row.Orphan
		);
	}

	let mut Context_Keys = String::new();

	for Row in &Graph.ContextKeys {
		let _ = writeln!(
			Context_Keys,
			"\tContextKeyRow {{ ID:{}, Module:{}, Referenced:{}, References:{}, LiveProfiles:{}, Orphan:{} }},",
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Module),
			Row.Referenced,
			Row.References,
			Row.LiveProfiles,
			Row.Orphan
		);
	}

	let mut API_Proposals = String::new();

	for Row in &Graph.APIProposals {
		let _ = writeln!(
			API_Proposals,
			"\tAPIProposalRow {{ ID:{}, Proposal:{}, EnabledBy:{}, LiveProfiles:{}, Orphan:{} }},",
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Proposal),
			Rust_Str(&Row.EnabledBy.join(",")),
			Row.LiveProfiles,
			Row.Orphan
		);
	}

	let mut Activation_Events = String::new();

	for Row in &Graph.ActivationEvents {
		let _ = writeln!(
			Activation_Events,
			"\tActivationEventRow {{ ID:{}, Event:{}, Extension:{}, Declared:{}, LiveProfiles:{}, Orphan:{} }},",
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Event),
			Rust_Str(&Row.Extension),
			Row.Declared,
			Row.LiveProfiles,
			Row.Orphan
		);
	}

	let mut Extension_Dependencies = String::new();

	for Row in &Graph.ExtensionDependencies {
		let _ = writeln!(
			Extension_Dependencies,
			"\tExtensionDependencyRow {{ ID:{}, From:{}, To:{}, Kind:{}, Resolved:{}, LiveProfiles:{}, Orphan:{} }},",
			Rust_Str(&Row.ID),
			Rust_Str(&Row.From),
			Rust_Str(&Row.To),
			Rust_Str(&Row.Kind),
			Row.Resolved,
			Row.LiveProfiles,
			Row.Orphan
		);
	}

	let mut Languages = String::new();

	for Row in &Graph.Languages {
		let _ = writeln!(
			Languages,
			"\tLanguageRow {{ ID:{}, Owners:{}, FileExtensions:{}, LiveProfiles:{}, Orphan:{} }},",
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Owners.join(",")),
			Rust_Str(&Row.FileExtensions.join(",")),
			Row.LiveProfiles,
			Row.Orphan
		);
	}

	let mut Grammars = String::new();

	for Row in &Graph.Grammars {
		let _ = writeln!(
			Grammars,
			"\tGrammarRow {{ ID:{}, Language:{}, ScopeName:{}, Path:{}, Owner:{}, LiveProfiles:{}, Orphan:{} }},",
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Language),
			Rust_Str(&Row.ScopeName),
			Rust_Str(&Row.Path),
			Rust_Str(&Row.Owner),
			Row.LiveProfiles,
			Row.Orphan
		);
	}

	let mut Themes = String::new();

	for Row in &Graph.Themes {
		let _ = writeln!(
			Themes,
			"\tThemeRow {{ ID:{}, Kind:{}, Label:{}, UITheme:{}, Path:{}, Owner:{}, LiveProfiles:{}, Orphan:{} }},",
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Kind),
			Rust_Str(&Row.Label),
			Rust_Str(&Row.UITheme),
			Rust_Str(&Row.Path),
			Rust_Str(&Row.Owner),
			Row.LiveProfiles,
			Row.Orphan
		);
	}

	let mut Extensions = String::new();

	for Row in &Graph.Extensions {
		let _ = writeln!(
			Extensions,
			"\tExtensionRow {{ ID:{}, Directory:{}, Version:{}, Main:{}, Browser:{}, LiveProfiles:{} }},",
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Directory),
			Rust_Str(&Row.Version),
			Rust_Str(&Row.Main),
			Rust_Str(&Row.Browser),
			Row.LiveProfiles
		);
	}

	let mut Modules = String::new();

	for Row in &Graph.WorkbenchModules {
		let _ = writeln!(
			Modules,
			"\tModuleRow {{ Module:{}, ReachableIn:{}, FactRefs:{}, LiveProfiles:{}, Orphan:{} }},",
			Rust_Str(&Row.Module),
			Rust_Str(&Row.ReachableIn.join(",")),
			Row.FactRefs,
			Row.LiveProfiles,
			Row.Orphan
		);
	}

	let mut Orphans = String::new();

	for Row in &Graph.Orphans {
		let _ = writeln!(
			Orphans,
			"\tOrphanRow {{ Kind:{}, ID:{}, Reason:{} }},",
			Rust_Str(&Row.Kind),
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Reason)
		);
	}

	let mut Prune_Candidates = String::new();

	for Row in &Graph.PruneCandidates {
		let _ = writeln!(
			Prune_Candidates,
			"\tPruneRow {{ Kind:{}, ID:{}, Reason:{}, Confidence:{} }},",
			Rust_Str(&Row.Kind),
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Reason),
			Rust_Str(&Row.Confidence)
		);
	}

	let mut Profiles = String::new();

	for Row in &Graph.Liveness {
		let _ = writeln!(
			Profiles,
			"\tProfileRow {{ Name:{}, Shell:{}, Workbench:{}, ExtensionHost:{}, Product:{}, Variant:{}, Features:{}, ReachableSides:{}, LiveEntries:{} }},",
			Rust_Str(&Row.Profile),
			Rust_Str(&Row.Shell),
			Rust_Str(&Row.Workbench),
			Rust_Str(&Row.ExtensionHost),
			Rust_Str(&Row.Product),
			Rust_Str(&Row.Variant),
			Rust_Str(&Row.Features.join(",")),
			Rust_Str(&Row.ReachableSides.join(",")),
			Rust_Str(&Row.LiveEntries.join(","))
		);
	}

	let mut IDs = String::new();

	IDs.push_str(&IDs_Module(
		"Configurations",
		&Graph
			.Configurations
			.iter()
			.map(|Each| (Each.Key.clone(), Each.Key.clone()))
			.collect::<Vec<_>>(),
	));

	IDs.push_str(&IDs_Module(
		"ContextKeys",
		&Graph
			.ContextKeys
			.iter()
			.map(|Each| (Each.ID.clone(), Each.ID.clone()))
			.collect::<Vec<_>>(),
	));

	IDs.push_str(&IDs_Module(
		"APIProposals",
		&Graph
			.APIProposals
			.iter()
			.map(|Each| (Each.ID.clone(), Each.ID.clone()))
			.collect::<Vec<_>>(),
	));

	IDs.push_str(&IDs_Module(
		"Views",
		&Graph
			.Views
			.iter()
			.map(|Each| (Each.ID.clone(), Each.ID.clone()))
			.collect::<Vec<_>>(),
	));

	IDs.push_str(&IDs_Module(
		"Languages",
		&Graph
			.Languages
			.iter()
			.map(|Each| (Each.ID.clone(), Each.ID.clone()))
			.collect::<Vec<_>>(),
	));

	let Digest = Rust_Str(&Graph.Digest);

	crate::Render::Template::Fill(
		include_str!("Render/Rust.template"),
		&[
			("DIGEST", Digest.as_str()),
			("COUNTS", Counts.as_str()),
			("COMMANDS", Commands.as_str()),
			("MENUS", Menus.as_str()),
			("KEYBINDINGS", Keybindings.as_str()),
			("EXTENSION_POINTS", Extension_Points.as_str()),
			("CONFIGURATIONS", Configurations.as_str()),
			("VIEWS", Views.as_str()),
			("VIEW_CONTAINERS", View_Containers.as_str()),
			("CONTEXT_KEYS", Context_Keys.as_str()),
			("API_PROPOSALS", API_Proposals.as_str()),
			("ACTIVATION_EVENTS", Activation_Events.as_str()),
			("EXTENSION_DEPENDENCIES", Extension_Dependencies.as_str()),
			("LANGUAGES", Languages.as_str()),
			("GRAMMARS", Grammars.as_str()),
			("THEMES", Themes.as_str()),
			("EXTENSIONS", Extensions.as_str()),
			("MODULES", Modules.as_str()),
			("ORPHANS", Orphans.as_str()),
			("PRUNE_CANDIDATES", Prune_Candidates.as_str()),
			("PROFILES", Profiles.as_str()),
			("IDS", IDs.as_str()),
		],
	)
}

/// Render the generated TypeScript projection.
pub fn TypeScript(Graph:&Graph) -> String {
	let Digest = Ts_Value(&Graph.Digest);

	let Counts = Ts_Value(&Graph.Counts);

	let Commands = Ts_Value(&Graph.Commands);

	let Menus = Ts_Value(&Graph.Menus);

	let Keybindings = Ts_Value(&Graph.Keybindings);

	let Extension_Points = Ts_Value(&Graph.ExtensionPoints);

	let Configurations = Ts_Value(&Graph.Configurations);

	let Views = Ts_Value(&Graph.Views);

	let View_Containers = Ts_Value(&Graph.ViewContainers);

	let Context_Keys = Ts_Value(&Graph.ContextKeys);

	let API_Proposals = Ts_Value(&Graph.APIProposals);

	let Activation_Events = Ts_Value(&Graph.ActivationEvents);

	let Extension_Dependencies = Ts_Value(&Graph.ExtensionDependencies);

	let Languages = Ts_Value(&Graph.Languages);

	let Grammars = Ts_Value(&Graph.Grammars);

	let Themes = Ts_Value(&Graph.Themes);

	let Extensions = Ts_Value(&Graph.Extensions);

	let Modules = Ts_Value(&Graph.WorkbenchModules);

	let Orphans = Ts_Value(&Graph.Orphans);

	let Prune_Candidates = Ts_Value(&Graph.PruneCandidates);

	let Profiles = Ts_Value(&Graph.Liveness);

	let Gates = Ts_Value(&Graph.Gates);

	crate::Render::Template::Fill(
		include_str!("Render/TypeScript.template"),
		&[
			("DIGEST", Digest.as_str()),
			("COUNTS", Counts.as_str()),
			("COMMANDS", Commands.as_str()),
			("MENUS", Menus.as_str()),
			("KEYBINDINGS", Keybindings.as_str()),
			("EXTENSION_POINTS", Extension_Points.as_str()),
			("CONFIGURATIONS", Configurations.as_str()),
			("VIEWS", Views.as_str()),
			("VIEW_CONTAINERS", View_Containers.as_str()),
			("CONTEXT_KEYS", Context_Keys.as_str()),
			("API_PROPOSALS", API_Proposals.as_str()),
			("ACTIVATION_EVENTS", Activation_Events.as_str()),
			("EXTENSION_DEPENDENCIES", Extension_Dependencies.as_str()),
			("LANGUAGES", Languages.as_str()),
			("GRAMMARS", Grammars.as_str()),
			("THEMES", Themes.as_str()),
			("EXTENSIONS", Extensions.as_str()),
			("MODULES", Modules.as_str()),
			("ORPHANS", Orphans.as_str()),
			("PRUNE_CANDIDATES", Prune_Candidates.as_str()),
			("PROFILES", Profiles.as_str()),
			("GATES", Gates.as_str()),
		],
	)
}

/// Render the compact per-profile liveness TypeScript projection.
///
/// Carries only the profile rows, gate expressions, digest and counts plus the
/// three profile-only gate helpers; the large command/module/extension row
/// tables stay in `TypeScript(Graph)`, so a build-time or runtime consumer
/// that only needs profile liveness imports a small module instead of the
/// multi-megabyte full projection.
pub fn Liveness_TypeScript(Graph:&Graph) -> String {
	let Digest = Ts_Value(&Graph.Digest);

	let Counts = Ts_Value(&Graph.Counts);

	let Profiles = Ts_Value(&Graph.Liveness);

	let Gates = Ts_Value(&Graph.Gates);

	crate::Render::Template::Fill(
		include_str!("Render/Liveness.template"),
		&[
			("DIGEST", Digest.as_str()),
			("COUNTS", Counts.as_str()),
			("PROFILES", Profiles.as_str()),
			("GATES", Gates.as_str()),
		],
	)
}

fn Column(
	Name:&str,
	Value:Store::Derived::Value::Enum,
) -> Store::Derived::Column::Type {
	Store::Derived::Column::Type { Name:Name.to_string(), Value }
}

fn Text(Name:&str, Value:&str) -> Store::Derived::Column::Type {
	Column(Name, Store::Derived::Value::Enum::Text(Value.to_string()))
}

fn Unsigned(Name:&str, Value:usize) -> Store::Derived::Column::Type {
	Column(Name, Store::Derived::Value::Enum::Unsigned(Value as u64))
}

fn Strings(Name:&str, Value:&[String]) -> Store::Derived::Column::Type {
	Column(Name, Store::Derived::Value::Enum::TextList(Value.to_vec()))
}

/// Build the typed `Derived::ContributionGraphReport` rows for the store.
///
/// One `Report` row carries the schema, digest and counts; every liveness,
/// orphan, prune-candidate, gate, finding and input row is keyed by its stable
/// section identity. No JSON is emitted.
pub fn Rows(Graph:&Graph) -> Vec<Store::Derived::Row::Type> {
	let Provenance = "Maintain.ContributionGraph@contribution-graph/1";

	let Source_Digest = Graph.Digest.as_str();

	let Row = |Key:String, Values:Vec<Store::Derived::Column::Type>| {
		Store::Derived::Row::Type {
			Kind:Store::Derived::Kind::Enum::ContributionGraphReport,
			Key,
			Values,
			Provenance:Provenance.to_string(),
			Source_Digest:Source_Digest.to_string(),
		}
	};

	let Counts = &Graph.Counts;

	let mut Out:Vec<Store::Derived::Row::Type> = vec![Row(
		String::from("Report"),
		vec![
			Text("Schema", "Land.ContributionGraph.Report/1"),
			Text("Digest", &Graph.Digest),
			Unsigned("Commands", Counts.Commands),
			Unsigned("Menus", Counts.Menus),
			Unsigned("Keybindings", Counts.Keybindings),
			Unsigned("ExtensionPoints", Counts.ExtensionPoints),
			Unsigned("Configurations", Counts.Configurations),
			Unsigned("Views", Counts.Views),
			Unsigned("ViewContainers", Counts.ViewContainers),
			Unsigned("ContextKeys", Counts.ContextKeys),
			Unsigned("APIProposals", Counts.APIProposals),
			Unsigned("ActivationEvents", Counts.ActivationEvents),
			Unsigned("ExtensionDependencies", Counts.ExtensionDependencies),
			Unsigned("Languages", Counts.Languages),
			Unsigned("Grammars", Counts.Grammars),
			Unsigned("Themes", Counts.Themes),
			Unsigned("Extensions", Counts.Extensions),
			Unsigned("WorkbenchModules", Counts.WorkbenchModules),
			Unsigned("Edges", Counts.Edges),
			Unsigned("Orphans", Counts.Orphans),
			Unsigned("PruneCandidates", Counts.PruneCandidates),
			Unsigned("Profiles", Counts.Profiles),
			Unsigned("Findings", Graph.Findings.len()),
			Unsigned("Gates", Graph.Gates.len()),
			Unsigned("Inputs", Graph.Inputs.len()),
			Unsigned("Liveness", Graph.Liveness.len()),
		],
	)];

	for Each in &Graph.Liveness {
		Out.push(Row(
			format!("Liveness/{}", Each.Profile),
			vec![
				Text("Profile", &Each.Profile),
				Text("Shell", &Each.Shell),
				Text("Workbench", &Each.Workbench),
				Text("ExtensionHost", &Each.ExtensionHost),
				Text("Product", &Each.Product),
				Text("Variant", &Each.Variant),
				Strings("Features", &Each.Features),
				Strings("ReachableSides", &Each.ReachableSides),
				Strings("LiveEntries", &Each.LiveEntries),
				Unsigned("LiveCommands", Each.LiveCommands),
				Unsigned("LiveMenus", Each.LiveMenus),
				Unsigned("LiveKeybindings", Each.LiveKeybindings),
				Unsigned("LiveConfigurations", Each.LiveConfigurations),
				Unsigned("LiveViews", Each.LiveViews),
				Unsigned("LiveViewContainers", Each.LiveViewContainers),
				Unsigned("LiveContextKeys", Each.LiveContextKeys),
				Unsigned("LiveAPIProposals", Each.LiveAPIProposals),
				Unsigned("LiveActivationEvents", Each.LiveActivationEvents),
				Unsigned(
					"LiveExtensionDependencies",
					Each.LiveExtensionDependencies,
				),
				Unsigned("LiveLanguages", Each.LiveLanguages),
				Unsigned("LiveGrammars", Each.LiveGrammars),
				Unsigned("LiveThemes", Each.LiveThemes),
				Unsigned("LiveExtensions", Each.LiveExtensions),
				Unsigned("LiveModules", Each.LiveModules),
				Unsigned("LiveExtensionPoints", Each.LiveExtensionPoints),
			],
		));
	}

	for (Index, Each) in Graph.Orphans.iter().enumerate() {
		Out.push(Row(
			format!("Orphan/{Index:05}"),
			vec![
				Text("Kind", &Each.Kind),
				Text("ID", &Each.ID),
				Text("Reason", &Each.Reason),
			],
		));
	}

	for Each in &Graph.PruneCandidates {
		Out.push(Row(
			format!("PruneCandidate/{}/{}", Each.Kind, Each.ID),
			vec![
				Text("Kind", &Each.Kind),
				Text("ID", &Each.ID),
				Text("Reason", &Each.Reason),
				Text("Confidence", &Each.Confidence),
			],
		));
	}

	for Each in &Graph.Gates {
		Out.push(Row(
			format!("Gate/{}", Each.Kind),
			vec![
				Text("Kind", &Each.Kind),
				Text("Expression", &Each.Expression),
			],
		));
	}

	for (Index, Each) in Graph.Findings.iter().enumerate() {
		Out.push(Row(
			format!("Finding/{Index:05}"),
			vec![
				Text("Severity", &Each.Severity),
				Text("Code", &Each.Code),
				Text("Message", &Each.Message),
				Text("Subject", Each.Subject.as_deref().unwrap_or("")),
			],
		));
	}

	for Each in &Graph.Inputs {
		Out.push(Row(
			format!("Input/{}", Each.Path),
			vec![
				Text("Path", &Each.Path),
				Text("SHA256", &Each.SHA256),
			],
		));
	}

	Out
}

/// Publish the typed contribution graph report rows into one store path.
pub fn Publish_To(
	Store_Path:&Path,
	Graph:&Graph,
) -> Result<usize, String> {
	if let Some(Parent) = Store_Path.parent() {
		std::fs::create_dir_all(Parent).map_err(|Why| {
			format!("create derived store directory {}: {Why}", Parent.display())
		})?;
	}

	Store::Derived::Publish::Fn(Store_Path, &Rows(Graph))
}

/// Publish the typed contribution graph report rows into
/// `Target/Knowledge.redb` below `Root`.
pub fn Publish(Root:&Path) -> Result<usize, String> {
	let Outcome = super::Derive::Derive(Root).map_err(|Why| Why.to_string())?;

	Publish_To(
		&Root.join("Target").join("Knowledge.redb"),
		&Outcome.Value,
	)
}

/// Fill the canonical certificate provenance fields from the typed graph.
pub fn Stamp(
	Input:&Input,

	Graph:&Graph,

	Outputs:&[(&str, &str)],

	Certificate:&mut Hosted::Derivation::Certificate,
) {
	use Hosted::Certificate::{DigestRow, Invariant};

	Certificate.Generator = String::from("Maintain ContributionGraph");

	Certificate.Regen =
		String::from("cargo run -q -p Maintain -- ContributionGraph Emit");

	Certificate.Policy = String::from("CheckedIn");

	Certificate.Inputs = Graph
		.Inputs
		.iter()
		.map(|Each| {
			match std::fs::read(Input.Root.join(&Each.Path)) {
				Ok(Bytes) => DigestRow::From_Bytes(&Each.Path, "File", &Bytes),

				Err(_) => {
					DigestRow {
						Path:Each.Path.clone(),
						Kind:String::from("Missing"),
						SHA256:String::new(),
						Bytes:0,
						Policy:String::new(),
					}
				},
			}
		})
		.collect();

	Certificate.Outputs = Outputs
		.iter()
		.map(|(Path, Text)| {
			DigestRow::From_Text(Path, Text).With_Policy("CheckedIn")
		})
		.collect();

	let Digest_Ok = super::Compute::Digest_Of(Graph) == Graph.Digest;

	let Schema_Ok = Graph.Schema == "Land.ContributionGraph/1";

	let Counts_Ok = Graph.Counts.Commands == Graph.Commands.len()
		&& Graph.Counts.Profiles == Graph.Liveness.len()
		&& Graph.Counts.Orphans == Graph.Orphans.len()
		&& Graph.Counts.PruneCandidates == Graph.PruneCandidates.len();

	Certificate.Invariants = vec![
		Invariant {
			ID:String::from("Digest"),

			Ok:Digest_Ok,

			Detail:Graph.Digest.clone(),
		},
		Invariant {
			ID:String::from("Schema"),

			Ok:Schema_Ok,

			Detail:Graph.Schema.clone(),
		},
		Invariant {
			ID:String::from("Counts"),

			Ok:Counts_Ok,

			Detail:format!(
				"commands={} profiles={} orphans={} prune={}",
				Graph.Counts.Commands,
				Graph.Counts.Profiles,
				Graph.Counts.Orphans,
				Graph.Counts.PruneCandidates
			),
		},
	];

	let mut Metadata = std::collections::BTreeMap::new();

	Metadata.insert(
		String::from("Digest"),
		serde_json::Value::String(Graph.Digest.clone()),
	);

	Metadata.insert(
		String::from("Counts"),
		serde_json::to_value(&Graph.Counts).unwrap_or(serde_json::Value::Null),
	);

	Metadata.insert(
		String::from("Schema"),
		serde_json::Value::String(Graph.Schema.clone()),
	);

	Metadata.insert(
		String::from("Findings"),
		serde_json::Value::from(Graph.Findings.len() as u64),
	);

	Certificate.Metadata = Metadata;

	Certificate.Findings = Graph
		.Findings
		.iter()
		.map(|Each| {
			let Severity = match Each.Severity.as_str() {
				"Error" => Hosted::Derivation::Severity::Error,

				"Warning" => Hosted::Derivation::Severity::Warning,

				_ => Hosted::Derivation::Severity::Note,
			};

			Hosted::Derivation::Finding::New(
				Domain_ID,
				Severity,
				Each.Code.as_str(),
				Each.Message.as_str(),
				Each.Subject.as_deref(),
			)
		})
		.collect();
}

/// Render the canonical `Land.Certificate/1` provenance document.
pub fn Certificate(
	Input:&Input,

	Graph:&Graph,

	Outputs:&[(&str, &str)],
) -> String {
	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<super::Derive::Domain>(Input)
		.unwrap_or_else(|_| Hosted::Derivation::Key(String::new()));

	let mut Certificate = Hosted::Derivation::Certificate {
		Schema:Hosted::Certificate::Schema.to_string(),

		Machine:Hosted::Derivation::MachineVersion.to_string(),

		Domain:Domain_ID.to_string(),

		Generator:String::new(),

		Version:Domain_Version.to_string(),

		Input:Key.clone(),

		Key,

		Dependencies:Vec::new(),

		Stages:Vec::new(),

		Inputs:Vec::new(),

		Outputs:Vec::new(),

		Findings:Vec::new(),

		Invariants:Vec::new(),

		Regen:String::new(),

		Policy:String::new(),

		Metadata:std::collections::BTreeMap::new(),
	};

	Stamp(Input, Graph, Outputs, &mut Certificate);

	Hosted::Certificate::JSON(&Certificate)
		.unwrap_or_else(|_| String::from("{}\n"))
}

/// Provenance hook body: fills the machine certificate with the same fields
/// the committed certificate carries.
pub fn Stamp_Provenance(
	Input:&Input,

	Graph:&Graph,

	Certificate:&mut Hosted::Derivation::Certificate,
) {
	let Rust_Text = Rust(Graph);

	let Ts_Text = TypeScript(Graph);

	let Liveness_Text = Liveness_TypeScript(Graph);

	let DCE_Text = super::DCE::Render::Rust(&super::DCE::Plan::Fn(Graph));

	Stamp(
		Input,
		Graph,
		&[
			(Rust_Path, Rust_Text.as_str()),
			(TypeScript_Path, Ts_Text.as_str()),
			(Liveness_TypeScript_Path, Liveness_Text.as_str()),
			(DCE_Rust_Path, DCE_Text.as_str()),
		],
		Certificate,
	);
}

/// Build the six write-if-changed artifacts rooted at the input root.
pub fn Artifacts(
	Input:&Input,

	Graph:&Graph,
) -> Vec<Hosted::Derivation::Artifact> {
	let Rust_Text = Rust(Graph);

	let Ts_Text = TypeScript(Graph);

	let Liveness_Text = Liveness_TypeScript(Graph);

	let DCE_Text = super::DCE::Render::Rust(&super::DCE::Plan::Fn(Graph));

	let Certificate_Text = Certificate(
		Input,
		Graph,
		&[
			(Rust_Path, Rust_Text.as_str()),
			(TypeScript_Path, Ts_Text.as_str()),
			(Liveness_TypeScript_Path, Liveness_Text.as_str()),
			(DCE_Rust_Path, DCE_Text.as_str()),
		],
	);

	vec![
		Hosted::Derivation::Artifact::New(
			Input.Root.join(Rust_Path),
			Rust_Text,
		),
		Hosted::Derivation::Artifact::New(
			Input.Root.join(TypeScript_Path),
			Ts_Text,
		),
		Hosted::Derivation::Artifact::New(
			Input.Root.join(Liveness_TypeScript_Path),
			Liveness_Text,
		),
		Hosted::Derivation::Artifact::New(
			Input.Root.join(DCE_Rust_Path),
			DCE_Text,
		),
		Hosted::Derivation::Artifact::New(
			Input.Root.join(Certificate_Path),
			Certificate_Text,
		),
	]
}
