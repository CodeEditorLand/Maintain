//! # ContributionGraph::DCE::Plan: classify High workbench-module prune candidates
//!
//! ## Contract
//!
//! - `Fn(&Graph) -> Plan`: one row per `PruneCandidate` whose `Kind` is
//!   `WorkbenchModule` and whose `Confidence` is `High`, sorted by `Module`.
//! - `MUST` keep every module the graph can already prove used:
//!   `required-entry` (a workbench or shipped boot entry), `reachable`
//!   (`ReachableIn` non-empty or `LiveProfiles > 0`),
//!   `imported-by-workbench-module` (`ImportedBy` non-empty),
//!   `no-fact-reference` (`FactRefs == 0`), `extension-contributed` (not under
//!   `vs/`), `unsupported-module-path` (not a `.ts`/`.tsx`/`.js` module under
//!   `vs/`).
//! - A row that survives every graph rule is `Candidate` with reason
//!   `graph-unreachable`: only Rest's compiled-tree importer guard can decide
//!   whether it is truly unused.
//! - `Digest` is the SHA-256 of the canonical
//!   `Module\tCompiled\tKind\tConfidence\tDisposition\tReason` lines in row
//!   order.
//!
//! ## Limits
//!
//! - The graph has no edges for the sessions, extension-host, standalone-editor
//!   or browser/electron boot entry graphs, so those modules stay `Candidate`
//!   here and are kept by Rest's guard, not by this classification.

use ::ContributionGraph::Model::{Graph, ModuleNode, PruneCandidate};

/// Schema tag of the emitted table.
pub const Schema:&str = "Land.ContributionDCE/1";

/// Policy version of the classification and of Rest's guard.
pub const Policy:&str = "contribution-dce/1";

/// Disposition of a row that only Rest's compiled-tree guard may blank.
pub const Candidate:&str = "Candidate";

/// Disposition of a row kept by a graph-provable rule.
pub const Kept:&str = "Kept";

/// One liveness row for a High-confidence workbench-module prune candidate.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {

	/// The original module id (the `.ts` source path in the graph).
	pub Module:String,

	/// The compiled `.js` locator Rest matches, or `Module` when unsupported.
	pub Compiled:String,

	/// Prune-candidate kind (`WorkbenchModule`).
	pub Kind:String,

	/// Prune-candidate confidence (`High`).
	pub Confidence:String,

	/// `Candidate` or `Kept`.
	pub Disposition:String,

	/// Stable kebab-case reason.
	pub Reason:String,
}

/// The derived contribution liveness plan.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {

	/// Schema tag (`Land.ContributionDCE/1`).
	pub Schema:String,

	/// Policy version (`contribution-dce/1`).
	pub Policy:String,

	/// Digest of the graph the plan was derived from.
	pub GraphDigest:String,

	/// Rows sorted by `Module`.
	pub Rows:Vec<Row>,

	/// Number of `Candidate` rows.
	pub Candidates:usize,

	/// Number of `Kept` rows.
	pub Kept:usize,

	/// SHA-256 of the canonical row lines.
	pub Digest:String,
}

/// The shipped boot entries that must never be blanked even if a graph edge
/// were missing. The browser/electron/sessions bundle entries come from Rest's
/// one entry registry; the three workbench mains and the extension-host and
/// standalone-editor entries are the graph's own roots.
fn Required_Entries() -> Vec<&'static str> {

	vec![
		"vs/workbench/workbench.common.main.ts",

		"vs/workbench/workbench.desktop.main.ts",

		"vs/workbench/workbench.web.main.ts",

		Common::Bundle::Workbench::Entries::Browser::Const,

		Common::Bundle::Workbench::Entries::Electron::Const,

		Common::Bundle::Workbench::Entries::Sessions::Const,

		"vs/editor/standalone/browser/standaloneEditor.ts",

		"vs/workbench/api/node/extensionHostProcess.ts",
	]
}

/// The compiled `.js` locator for a module id, when it is a supported module
/// under `vs/`.
pub fn Compiled_Of(Module:&str) -> Option<String> {

	if !Module.starts_with("vs/") {
		return None;
	}

	for Suffix in [".tsx", ".ts", ".js"] {
		if let Some(Stem) = Module.strip_suffix(Suffix) {
			return Some(format!("{Stem}.js"));
		}
	}

	None
}

/// Whether a module is one of the shipped entry modules.
fn Required_Entry(Module:&str, Compiled:&str) -> bool {

	Required_Entries().iter().any(|Each| *Each == Module || *Each == Compiled)
}

/// Classify one High workbench-module prune candidate.
fn Classify(
	Module:&str,

	Graph:&Graph,

	Nodes:&BBTreeMap<&str, &ModuleNode>,
) -> (String, String, String) {

	let Some(Compiled) = Compiled_Of(Module) else {
		let Reason = match Module.starts_with("vs/") {
			true => "unsupported-module-path",

			false => "extension-contributed",
		};

		return (Module.to_string(), Kept.to_string(), Reason.to_string());
	};

	if Required_Entry(Module, &Compiled) {
		return (Compiled, Kept.to_string(), String::from("required-entry"));
	}

	if let Some(Node) = Nodes.get(Module) {
		if !Node.ImportedBy.is_empty() {
			return (
				Compiled,

				Kept.to_string(),

				String::from("imported-by-workbench-module"),
			);
		}

		if Node.LiveProfiles > 0 || !Node.ReachableIn.is_empty() {
			return (Compiled, Kept.to_string(), String::from("reachable"));
		}

		if Node.FactRefs == 0 {
			return (
				Compiled,

				Kept.to_string(),

				String::from("no-fact-reference"),
			);
		}
	}

	(Compiled, Candidate.to_string(), String::from("graph-unreachable"))
}

/// The canonical text hashed into `Plan.Digest`.
pub fn Canonical(Rows:&[Row]) -> String {

	let mut Out = String::new();

	for Row in Rows {
		let _ = write!(
			Out,

			"{}\t{}\t{}\t{}\t{}\t{}\n",

			Row.Module,

			Row.Compiled,

			Row.Kind,

			Row.Confidence,

			Row.Disposition,

			Row.Reason
		);
	}

	Out
}

/// Derive the liveness plan from the typed contribution graph.
pub fn Fn(Graph:&Graph) -> Plan {

	let Nodes:BBTreeMap<&str, &ModuleNode> = Graph
		.WorkbenchModules
		.iter()
		.map(|Each| (Each.Module.as_str(), Each))
		.collect();

	let mut Selected:Vec<&PruneCandidate> = Graph
		.PruneCandidates
		.iter()
		.filter(|Each| {
			Each.Kind == "WorkbenchModule" && Each.Confidence == "High"
		})
		.collect();

	Selected.sort_by(|A, B| A.ID.cmp(&B.ID).then(A.Reason.cmp(&B.Reason)));

	let mut Rows:Vec<Row> = Vec::new();

	let mut Seen:BBTreeMap<&str, ()> = BBTreeMap::new();

	for Each in Selected {
		if Seen.insert(Each.ID.as_str(), ()).is_some() {
			continue;
		}

		let (Compiled, Disposition, Reason) = Classify(&Each.ID, Graph, &Nodes);

		Rows.push(Row {
			Module:Each.ID.clone(),
			Compiled,
			Kind:Each.Kind.clone(),
			Confidence:Each.Confidence.clone(),
			Disposition,
			Reason,
		});
	}

	Rows.sort_by(|A, B| A.Module.cmp(&B.Module));

	let Candidates =
		Rows.iter().filter(|Each| Each.Disposition == Candidate).count();

	let Kept_Count = Rows.len().saturating_sub(Candidates);

	let Digest = Hosted::Digest::Bytes::Fn(Canonical(&Rows).as_bytes());

	Plan {
		Schema:Schema.to_string(),

		Policy:Policy.to_string(),

		GraphDigest:Graph.Digest.clone(),

		Rows,

		Candidates,

		Kept:Kept_Count,

		Digest,
	}
}

/// Check the structural invariants of a plan.
pub fn Validate(Plan:&Plan) -> Result<(), String> {

	if Plan.Schema != Schema {
		return Err(format!(
			"contribution DCE plan schema `{}` is not {Schema}",

			Plan.Schema
		));
	}

	if Plan.Policy != Policy {
		return Err(format!(
			"contribution DCE plan policy `{}` is not {Policy}",

			Plan.Policy
		));
	}

	let mut Previous:Option<&str> = None;

	for Row in &Plan.Rows {
		if Row.Kind != "WorkbenchModule" || Row.Confidence != "High" {
			return Err(format!(
				"contribution DCE row {} is not a High WorkbenchModule candidate ({} / {})",

				Row.Module, Row.Kind, Row.Confidence
			));
		}

		if Row.Reason.is_empty() || Row.Module.is_empty() {
			return Err(String::from(
				"contribution DCE row has an empty module or reason",
			));
		}

		if let Some(Last) = Previous {
			if Row.Module.as_str() <= Last {
				return Err(format!(
					"contribution DCE rows are not strictly sorted at {}",

					Row.Module
				));
			}
		}

		Previous = Some(Row.Module.as_str());

		match Row.Disposition.as_str() {
			"Candidate" => {
				if !Row.Compiled.starts_with("vs/")

					|| !Row.Compiled.ends_with(".js")

				{
					return Err(format!(
						"contribution DCE candidate {} has a non-compiled locator `{}`",

						Row.Module, Row.Compiled
					));
				}

				if Row.Reason != "graph-unreachable" {
					return Err(format!(
						"contribution DCE candidate {} has reason `{}`",

						Row.Module, Row.Reason
					));
				}
			},

			"Kept" => {},

			Other => {
				return Err(format!(
					"contribution DCE row {} has unknown disposition `{Other}`",

					Row.Module
				));
			},
		}
	}

	let Candidates =
		Plan.Rows.iter().filter(|Each| Each.Disposition == Candidate).count();

	if Candidates != Plan.Candidates
		|| Plan.Kept != Plan.Rows.len().saturating_sub(Candidates)

	{
		return Err(format!(
			"contribution DCE counts candidates={} kept={} disagree with {} rows",

			Plan.Candidates,

			Plan.Kept,

			Plan.Rows.len()
		));
	}

	let Expected = Hosted::Digest::Bytes::Fn(Canonical(&Plan.Rows).as_bytes());

	if Expected != Plan.Digest {
		return Err(format!(
			"contribution DCE plan digest mismatch: recorded {} != computed {Expected}",

			Plan.Digest
		));
	}

	Ok(())
}

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
