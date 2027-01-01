//! # ContributionGraph::Render: typed Rust/TypeScript projections and receipts
//!
//! ## Contract
//!
//! - `Artifacts(&Input, &Graph) -> Vec<Artifact>`: five deterministic
//!   write-if-changed artifacts:
//!   `Element/Maintain/Configuration/Generated/ContributionGraph.rs` (folded
//!   digest, counts and `Counts` type only),
//!   `Element/Maintain/Configuration/Generated/ContributionGraph.ts` (row type
//!   declarations, digest and counts only),
//!   `Element/Maintain/Configuration/Generated/ContributionGraphLiveness.ts`
//!   (compact per-profile liveness: shared string pool plus positional profile
//!   and gate rows decoded at load, digest and counts only, consumable without
//!   importing the full row tables),
//!   `Element/Rest/Configuration/Generated/ContributionLiveness.rs` (the typed
//!   High workbench-module liveness table compiled into Rest's opt-in
//!   `Disable::Liveness` guard; see `DCE`) and
//!   `.config/land/generated/contribution-graph/Certificate.json` (input/output
//!   SHA-256 provenance).
//! - `Rows(&Graph) -> Vec<Row::DerivedRowType>` projects every per-entity graph row, the
//!   structured report and the liveness rows into typed
//!   `Derived::ContributionGraphReport` rows; `Publish_To` / `Publish` store
//!   them in `Target/Knowledge.redb`. No JSON report is emitted.
//! - `MUST` emit identical text for identical `Graph` values; tables are
//!   already sorted by `Compute` (mechanism: deterministic rendering).
//! - Refuses nothing: an empty table renders `&[]` / `[]`; a serialization
//!   failure yields an empty JSON string rather than a panic.
//!
//! ## Limits
//!
//! - The compile-time Rust/TypeScript projections carry only the folded digest,
//!   counts and types; the row data lives in `Target/Knowledge.redb`.
//! - Output hashes in the certificate cover the sibling generated artifacts
//!   (Rust, TypeScript, compact liveness TypeScript and Rest liveness table),
//!   not the certificate itself (no self-reference).

use std::{fmt::Write as _, path::Path};

use bbtree::unsync::BBTreeMap;

use super::Derive::Input;

use ::ContributionGraph::Model::*;

/// Domain id recorded in the certificate.
pub const Domain_ID:&str = "Maintain.ContributionGraph";

/// Domain semantic version recorded in the certificate.
pub const Domain_Version:&str = "contribution-graph/1";

/// Producer name recorded in the generated banner and certificate.
pub const Generator_ID:&str = "Maintain ContributionGraph";

/// Exact regeneration command recorded in the certificate and ledger.
pub const Regen:&str = "cargo run -q -p Maintain -- ContributionGraph Emit";

/// The shared provenance identity of this generator.
pub fn Provenance_Generator() -> Hosted::Provenance::Emit::Generator {

	Hosted::Provenance::Emit::Generator::New(
		Generator_ID,

		Domain_Version,

		Domain_ID,

		Regen,
	)
}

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
	Common::Profile::Layout::Build::GeneratedContributionGraphCertificate::Const;

fn Ts_Value<T:serde::Serialize>(Value:&T) -> String {

	serde_json::to_string(Value).unwrap_or_else(|_| String::from("null"))
}

fn SHA(Text:&str) -> String { Hosted::Digest::Bytes::Fn(Text.as_bytes()) }

/// Render the generated Rust projection: the digest, counts and row types only;
/// every per-entity row is published as a typed
/// `Derived::ContributionGraphReport` row in `Target/Knowledge.redb`.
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

	let Digest = format!("{:?}", Graph.Digest);

	::Generator::Render::Template::Fill(
		include_str!("Render/Rust.template"),

		&[("DIGEST", Digest.as_str()), ("COUNTS", Counts.as_str())],
	)
}

/// Render the generated TypeScript projection: the row type declarations,
/// digest and counts only; the per-entity rows live in `Target/Knowledge.redb`
/// and the compact per-profile liveness projection stays in
/// `ContributionGraphLiveness.ts`.
pub fn TypeScript(Graph:&Graph) -> String {

	let Digest = Ts_Value(&Graph.Digest);

	let Counts = Ts_Value(&Graph.Counts);

	::Generator::Render::Template::Fill(
		include_str!("Render/TypeScript.template"),

		&[("DIGEST", Digest.as_str()), ("COUNTS", Counts.as_str())],
	)
}

/// Render the compact per-profile liveness TypeScript projection.
///
/// Carries only the profile rows, gate expressions, digest and counts plus the
/// three profile-only gate helpers; the command/module/extension row tables
/// live in `Target/Knowledge.redb` as `Derived::ContributionGraphReport` rows,
/// so a build-time or runtime consumer that only needs profile liveness imports
/// a small module. The profile and gate text columns share one string pool and
/// the rows are positional tuples decoded at load, so the repeated field names
/// and strings are emitted once. The profile lookup binary-searches the sorted
/// `PROFILES` table.
pub fn Liveness_TypeScript(Graph:&Graph) -> String {

	let Digest = Ts_Value(&Graph.Digest);

	let Counts = Ts_Value(&Graph.Counts);

	let mut Pool:Vec<String> = Vec::new();

	let mut Seen:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Profiles:Vec<String> = Vec::new();

	for Each in &Graph.Liveness {
		let Profile = Intern(&mut Pool, &mut Seen, &Each.Profile);

		let Shell = Intern(&mut Pool, &mut Seen, &Each.Shell);

		let Workbench = Intern(&mut Pool, &mut Seen, &Each.Workbench);

		let ExtensionHost = Intern(&mut Pool, &mut Seen, &Each.ExtensionHost);

		let Product = Intern(&mut Pool, &mut Seen, &Each.Product);

		let Variant = Intern(&mut Pool, &mut Seen, &Each.Variant);

		let Features = Liveness_Indices(&mut Pool, &mut Seen, &Each.Features);

		let ReachableSides =
			Liveness_Indices(&mut Pool, &mut Seen, &Each.ReachableSides);

		let LiveEntries =
			Liveness_Indices(&mut Pool, &mut Seen, &Each.LiveEntries);

		Profiles.push(format!(
			"\t[{}, {}, {}, {}, {}, {}, [{}], [{}], [{}], {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}],",

			Profile,

			Shell,

			Workbench,

			ExtensionHost,

			Product,

			Variant,

			Features,

			ReachableSides,

			LiveEntries,

			Each.LiveCommands,

			Each.LiveMenus,

			Each.LiveKeybindings,

			Each.LiveConfigurations,

			Each.LiveViews,

			Each.LiveViewContainers,

			Each.LiveContextKeys,

			Each.LiveAPIProposals,

			Each.LiveActivationEvents,

			Each.LiveExtensionDependencies,

			Each.LiveLanguages,

			Each.LiveGrammars,

			Each.LiveThemes,

			Each.LiveExtensions,

			Each.LiveModules,

			Each.LiveExtensionPoints,
		));
	}

	let mut Gates:Vec<String> = Vec::new();

	for Each in &Graph.Gates {
		Gates.push(format!(
			"\t[{}, {}],",

			Intern(&mut Pool, &mut Seen, &Each.Kind),

			Intern(&mut Pool, &mut Seen, &Each.Expression),
		));
	}

	let Strings:Vec<String> =
		Pool.iter().map(|Each| format!("\t{},", Ts_Value(Each))).collect();

	let Strings_Text = Strings.join("\n");

	let Profiles_Text = Profiles.join("\n");

	let Gates_Text = Gates.join("\n");

	::Generator::Render::Template::Fill(
		include_str!("Render/Liveness.template"),

		&[
			("DIGEST", Digest.as_str()),

			("COUNTS", Counts.as_str()),

			("STRINGS", Strings_Text.as_str()),

			("PROFILES", Profiles_Text.as_str()),

			("GATES", Gates_Text.as_str()),
		],
	)
}

/// Intern one liveness string in the shared pool, returning its index.
fn Intern(
	Pool:&mut Vec<String>,

	Seen:&mut BBTreeMap<String, usize>,

	Text:&str,
) -> usize {

	if let Some(At) = Seen.get(Text) {
		return *At;
	}

	let At = Pool.len();

	Pool.push(Text.to_string());

	Seen.insert(Text.to_string(), At);

	At
}

/// Map one string list to its comma-separated pool indices.
fn Liveness_Indices(
	Pool:&mut Vec<String>,

	Seen:&mut BBTreeMap<String, usize>,

	Values:&[String],
) -> String {

	Values
		.iter()
		.map(|Each| Intern(Pool, Seen, Each).to_string())
		.collect::<Vec<String>>()
		.join(", ")
}

fn Column(
	Name:&str,

	Value:Store::Derived::Value::DerivedValueEnum,
) -> Store::Derived::Column::DerivedColumn {

	Store::Derived::Column::DerivedColumn { Name:Name.to_string(), Value }
}

fn Text(Name:&str, Value:&str) -> Store::Derived::Column::DerivedColumn {

	Column(Name, Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()))
}

fn Unsigned(Name:&str, Value:usize) -> Store::Derived::Column::DerivedColumn {

	Column(Name, Store::Derived::Value::DerivedValueEnum::Unsigned(Value as u64))
}

fn Flag(Name:&str, Value:bool) -> Store::Derived::Column::DerivedColumn {

	Column(Name, Store::Derived::Value::DerivedValueEnum::Flag(Value))
}

fn Strings(Name:&str, Value:&[String]) -> Store::Derived::Column::DerivedColumn {

	Column(Name, Store::Derived::Value::DerivedValueEnum::TextList(Value.to_vec()))
}

/// Build the typed `Derived::ContributionGraphReport` rows for the store.
///
/// One `Report` row carries the schema, digest and counts; every command, menu,
/// keybinding, extension point, configuration, view, view container, context
/// key, API proposal, activation event, extension dependency, language,
/// grammar, theme, extension, workbench module, edge, liveness, orphan,
/// prune-candidate, gate, finding and input row is keyed by its section
/// identity. No JSON is emitted.
pub fn Rows(Graph:&Graph) -> Vec<Store::Derived::Row::DerivedRowType> {

	let Source_Digest = Graph.Digest.as_str();

	let Row = |Key:String, Values:Vec<Store::Derived::Column::DerivedColumn>| {
		Store::Derived::Row::DerivedRowType {
			Kind:Store::Derived::Kind::DerivedKindEnum::ContributionGraphReport,

			Key,

			Values,

			Provenance:"Maintain.ContributionGraph@contribution-graph/1"
				.to_string(),

			Source_Digest:Source_Digest.to_string(),
		}
	};

	let Counts = &Graph.Counts;

	let mut Out:Vec<Store::Derived::Row::DerivedRowType> = vec![Row(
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

			vec![Text("Path", &Each.Path), Text("SHA256", &Each.SHA256)],
		));
	}

	for (Index, Each) in Graph.Commands.iter().enumerate() {
		Out.push(Row(
			format!("Command/{Index:05}"),

			vec![
				Text("ID", &Each.ID),

				Text("Side", &Each.Side),

				Strings("Owners", &Each.Owners),

				Strings("Modules", &Each.Modules),

				Unsigned("MenuRefs", Each.MenuRefs),

				Unsigned("KeybindingRefs", Each.KeybindingRefs),

				Unsigned("ActivationRefs", Each.ActivationRefs),

				Unsigned("ExtensionRefs", Each.ExtensionRefs),

				Unsigned("LiveProfiles", Each.LiveProfiles),

				Flag("Orphan", Each.Orphan),
			],
		));
	}

	for (Index, Each) in Graph.Menus.iter().enumerate() {
		Out.push(Row(
			format!("Menu/{Index:05}"),

			vec![
				Text("ID", &Each.ID),

				Text("Command", &Each.Command),

				Text("Menu", &Each.Menu),

				Text("When", &Each.When),

				Text("Group", &Each.Group),

				Text("Module", &Each.Module),

				Unsigned("Line", Each.Line as usize),

				Text("Source", &Each.Source),

				Flag("CommandKnown", Each.CommandKnown),

				Unsigned("LiveProfiles", Each.LiveProfiles),

				Flag("Orphan", Each.Orphan),
			],
		));
	}

	for (Index, Each) in Graph.Keybindings.iter().enumerate() {
		Out.push(Row(
			format!("Keybinding/{Index:05}"),

			vec![
				Text("ID", &Each.ID),

				Text("Command", &Each.Command),

				Text("Key", &Each.Key),

				Text("When", &Each.When),

				Text("Platform", &Each.Platform),

				Text("Module", &Each.Module),

				Unsigned("Line", Each.Line as usize),

				Text("Source", &Each.Source),

				Flag("CommandKnown", Each.CommandKnown),

				Unsigned("LiveProfiles", Each.LiveProfiles),

				Flag("Orphan", Each.Orphan),
			],
		));
	}

	for (Index, Each) in Graph.ExtensionPoints.iter().enumerate() {
		Out.push(Row(
			format!("ExtensionPoint/{Index:05}"),

			vec![
				Text("ID", &Each.ID),

				Text("Owner", &Each.Owner),

				Text("Module", &Each.Module),

				Unsigned("Line", Each.Line as usize),

				Unsigned("LiveProfiles", Each.LiveProfiles),

				Flag("Orphan", Each.Orphan),
			],
		));
	}

	for (Index, Each) in Graph.Configurations.iter().enumerate() {
		Out.push(Row(
			format!("Configuration/{Index:05}"),

			vec![
				Text("Key", &Each.Key),

				Text("Type", &Each.Type),

				Text("Source", &Each.Source),

				Text("Module", &Each.Module),

				Unsigned("Line", Each.Line as usize),

				Unsigned("LiveProfiles", Each.LiveProfiles),

				Flag("Orphan", Each.Orphan),
			],
		));
	}

	for (Index, Each) in Graph.Views.iter().enumerate() {
		Out.push(Row(
			format!("View/{Index:05}"),

			vec![
				Text("ID", &Each.ID),

				Text("Container", &Each.Container),

				Text("Name", &Each.Name),

				Text("When", &Each.When),

				Text("Source", &Each.Source),

				Text("Module", &Each.Module),

				Unsigned("Line", Each.Line as usize),

				Flag("ContainerKnown", Each.ContainerKnown),

				Unsigned("LiveProfiles", Each.LiveProfiles),

				Flag("Orphan", Each.Orphan),
			],
		));
	}

	for (Index, Each) in Graph.ViewContainers.iter().enumerate() {
		Out.push(Row(
			format!("ViewContainer/{Index:05}"),

			vec![
				Text("ID", &Each.ID),

				Text("Location", &Each.Location),

				Text("Title", &Each.Title),

				Text("Source", &Each.Source),

				Text("Module", &Each.Module),

				Unsigned("Line", Each.Line as usize),

				Unsigned("LiveProfiles", Each.LiveProfiles),

				Flag("Orphan", Each.Orphan),
			],
		));
	}

	for (Index, Each) in Graph.ContextKeys.iter().enumerate() {
		Out.push(Row(
			format!("ContextKey/{Index:05}"),

			vec![
				Text("ID", &Each.ID),

				Text("Module", &Each.Module),

				Unsigned("Line", Each.Line as usize),

				Flag("Referenced", Each.Referenced),

				Unsigned("References", Each.References),

				Unsigned("LiveProfiles", Each.LiveProfiles),

				Flag("Orphan", Each.Orphan),
			],
		));
	}

	for (Index, Each) in Graph.APIProposals.iter().enumerate() {
		Out.push(Row(
			format!("APIProposal/{Index:05}"),

			vec![
				Text("ID", &Each.ID),

				Text("Proposal", &Each.Proposal),

				Strings("EnabledBy", &Each.EnabledBy),

				Unsigned("LiveProfiles", Each.LiveProfiles),

				Flag("Orphan", Each.Orphan),
			],
		));
	}

	for (Index, Each) in Graph.ActivationEvents.iter().enumerate() {
		Out.push(Row(
			format!("ActivationEvent/{Index:05}"),

			vec![
				Text("ID", &Each.ID),

				Text("Event", &Each.Event),

				Text("Extension", &Each.Extension),

				Flag("Declared", Each.Declared),

				Unsigned("LiveProfiles", Each.LiveProfiles),

				Flag("Orphan", Each.Orphan),
			],
		));
	}

	for (Index, Each) in Graph.ExtensionDependencies.iter().enumerate() {
		Out.push(Row(
			format!("ExtensionDependency/{Index:05}"),

			vec![
				Text("ID", &Each.ID),

				Text("From", &Each.From),

				Text("To", &Each.To),

				Text("Kind", &Each.Kind),

				Flag("Resolved", Each.Resolved),

				Unsigned("LiveProfiles", Each.LiveProfiles),

				Flag("Orphan", Each.Orphan),
			],
		));
	}

	for (Index, Each) in Graph.Languages.iter().enumerate() {
		Out.push(Row(
			format!("Language/{Index:05}"),

			vec![
				Text("ID", &Each.ID),

				Strings("Owners", &Each.Owners),

				Strings("FileExtensions", &Each.FileExtensions),

				Unsigned("LiveProfiles", Each.LiveProfiles),

				Flag("Orphan", Each.Orphan),
			],
		));
	}

	for (Index, Each) in Graph.Grammars.iter().enumerate() {
		Out.push(Row(
			format!("Grammar/{Index:05}"),

			vec![
				Text("ID", &Each.ID),

				Text("Language", &Each.Language),

				Text("ScopeName", &Each.ScopeName),

				Text("Path", &Each.Path),

				Text("Owner", &Each.Owner),

				Unsigned("LiveProfiles", Each.LiveProfiles),

				Flag("Orphan", Each.Orphan),
			],
		));
	}

	for (Index, Each) in Graph.Themes.iter().enumerate() {
		Out.push(Row(
			format!("Theme/{Index:05}"),

			vec![
				Text("ID", &Each.ID),

				Text("Kind", &Each.Kind),

				Text("Label", &Each.Label),

				Text("UITheme", &Each.UITheme),

				Text("Path", &Each.Path),

				Text("Owner", &Each.Owner),

				Unsigned("LiveProfiles", Each.LiveProfiles),

				Flag("Orphan", Each.Orphan),
			],
		));
	}

	for (Index, Each) in Graph.Extensions.iter().enumerate() {
		Out.push(Row(
			format!("Extension/{Index:05}"),

			vec![
				Text("ID", &Each.ID),

				Text("Directory", &Each.Directory),

				Text("Version", &Each.Version),

				Text("Main", &Each.Main),

				Text("Browser", &Each.Browser),

				Unsigned("LiveProfiles", Each.LiveProfiles),
			],
		));
	}

	for (Index, Each) in Graph.WorkbenchModules.iter().enumerate() {
		Out.push(Row(
			format!("Module/{Index:05}"),

			vec![
				Text("Module", &Each.Module),

				Strings("ReachableIn", &Each.ReachableIn),

				Strings("ImportedBy", &Each.ImportedBy),

				Unsigned("FactRefs", Each.FactRefs),

				Unsigned("LiveProfiles", Each.LiveProfiles),

				Flag("Orphan", Each.Orphan),
			],
		));
	}

	for (Index, Each) in Graph.Edges.iter().enumerate() {
		Out.push(Row(
			format!("Edge/{Index:05}"),

			vec![
				Text("From", &Each.From),

				Text("To", &Each.To),

				Text("Kind", &Each.Kind),
			],
		));
	}

	Out
}

/// Publish the typed contribution graph report rows into one store path.
pub fn Publish_To(Store_Path:&Path, Graph:&Graph) -> Result<usize, String> {

	if let Some(Parent) = Store_Path.parent() {
		std::fs::create_dir_all(Parent).map_err(|Why| {
			format!(
				"create derived store directory {}: {Why}",

				Parent.display()
			)
		})?;
	}

	Store::Derived::Publish::Fn(Store_Path, &Rows(Graph))
}

/// Publish the typed contribution graph report rows into
/// `Target/Knowledge.redb` below `Root`.
pub fn Publish(Root:&Path) -> Result<usize, String> {

	let Outcome = super::Derive::Derive(Root).map_err(|Why| Why.to_string())?;

	let Rows = Publish_To(
		&Root.join(Common::Profile::Layout::Build::StoreFile::Const),

		&Outcome.Value,
	)?;

	let _ = Hosted::Scan::Cache::Collect_After_Write(Root);

	Ok(Rows)
}

/// Fill the canonical certificate provenance fields from the typed graph.
pub fn Stamp(
	_Input:&Input,

	Graph:&Graph,

	Outputs:&[(&str, &str)],

	Certificate:&mut Hosted::Derivation::Certificate,
) {

	use Hosted::Certificate::{DigestRow, Invariant};

	Hosted::Provenance::Emit::Attach(&Provenance_Generator(), Certificate);

	Certificate.Inputs = Graph
		.Inputs
		.iter()
		.map(|Each| {
			DigestRow {
				Path:Each.Path.clone(),
				Kind:String::from("File"),
				SHA256:Each.SHA256.clone(),
				Bytes:0,
				Policy:String::new(),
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

	let mut Metadata = BBTreeMap::new();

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
			Hosted::Derivation::Finding::New(
				Domain_ID,

				match Each.Severity.as_str() {
					"Error" => Hosted::Derivation::Severity::Error,

					"Warning" => Hosted::Derivation::Severity::Warning,

					_ => Hosted::Derivation::Severity::Note,
				},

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

	let mut Certificate =
		Hosted::Provenance::Emit::Draft(&Provenance_Generator(), &Key, &[]);

	Stamp(Input, Graph, Outputs, &mut Certificate);

	Hosted::Provenance::Emit::JSON(&Certificate)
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

/// Build the five write-if-changed artifacts rooted at the input root.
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
