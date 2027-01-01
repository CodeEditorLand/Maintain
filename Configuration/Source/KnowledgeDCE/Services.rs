//! # KnowledgeDCE::Services: the static DI service graph stage
//!
//! ## Contract
//!
//! - `Analyze(Root, Ingested, Decisions, Previous) -> ServicesOutcome`: call
//!   the Rust `ServiceGraph::Validate::Fn` (`Witness: false`), reduce it to the
//!   compact per-sides prune view the plan and state embed, and reuse the
//!   previous `State.json` result when the content-addressed key still matches.
//! - `MUST` call `::ServiceGraph::Validate`, `ProfileReachability`,
//!   `DisableWitnessModules` and `DisabledImpact`; never a JavaScript script.
//! - `Key = sha256(Canonical([MachineVersion, "services", factsDigest,
//!   ServiceGraphVersion, InputDigests]))`, where `InputDigests` are content
//!   digests of the files the service graph actually reads: the editor's
//!   `vs/**/*.ts`, the Sky/Wind bag-reader sources (`.ts`, `.tsx`, `.js`,
//!   `.mjs`), Mountain's `*.rs` and the Rest accessor source. No mtimes are
//!   folded in, so a fresh checkout with the same bytes has the same key.
//!
//! ## Limits
//!
//! - Returns `Result: None` with `Error: Some(message)` when the service graph
//!   refuses; the `service-graph-health` invariant then fails.
//! - A cache hit trusts the recorded compact result and does not re-validate.

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::Value;
use ::Generator::KnowledgeDCE::{
	Contract::{
		MachineVersion,
		ServiceGraphAccessorSource,
		ServiceGraphInputTrees,
		ServiceGraphVersion,
	},
	JSON::{Canonical, Normalize, Object, SHA256, Strings, Text},
};

/// The services stage outcome.
#[derive(Clone, Debug)]
pub struct ServicesOutcome {
	pub Key: String,

	pub Result: Option<Value>,

	pub Error: Option<String>,
}

/// The directory and extensions `ServiceGraph` parses for one input tree.
fn Tree_Scope(Tree: &str) -> (PathBuf, &'static [&'static str]) {
	match Tree {
		"Dependency/Microsoft/Dependency/Editor/src" => {
			(
				PathBuf::from("Dependency/Microsoft/Dependency/Editor/src/vs"),
				&[".ts"],
			)
		},

		"Element/Mountain/Configuration/Source" => {
			(PathBuf::from("Element/Mountain/Configuration/Source"), &[".rs"])
		},

		_ => (PathBuf::from(Tree), &[".ts", ".tsx", ".js", ".mjs"]),
	}
}

/// Recursively list files under `Directory` whose name ends with an extension.
fn Walk_Files(
	Directory: &Path,

	Extensions: &[&str],

	Output: &mut Vec<PathBuf>,
) {
	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &[],

		Suffixes: Extensions,

		Skip_Directories: &[],

		Skip_Directory_Prefix: &[],

		Skip_File: None,

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: true,

		Refuse_Errors: false,
	};

	Output.extend(Hosted::Scan::Files::Fn(Directory, &Options));
}

/// A content digest of one input tree, narrowed to the files the service graph
/// actually reads (`relative:sha256(content)` rows).
fn TreeContentDigest(Root: &Path, Tree: &str) -> String {
	let (Relative_Base, Extensions) = Tree_Scope(Tree);

	let mut Files: Vec<PathBuf> = Vec::new();

	Walk_Files(&Root.join(&Relative_Base), Extensions, &mut Files);

	let mut Rows: Vec<String> = Vec::new();

	for File in Files {
		let Ok((Digest, _)) = Hosted::Digest::Stream::Read(&File) else {
			continue;
		};

		let Relative = Hosted::Path::Relative_Or::Fn(Root, &File);

		Rows.push(format!("{Relative}:{Digest}"));
	}

	SHA256(&Rows.join("\n"))
}

/// A single-file content digest (`"missing"` when the file is absent).
fn FileContentDigest(Root: &Path, Relative: &str) -> String {
	match Hosted::Digest::Stream::Read(&Root.join(Relative)) {
		Ok((Digest, _)) => Digest,

		Err(_) => "missing".to_string(),
	}
}

/// The content-addressed services-stage key.
fn Stage_Key(
	FactsDigest: &str,

	TreeDigests: &BBTreeMap<String, String>,
) -> String {
	let TreeValue = Value::Object(
		TreeDigests
			.iter()
			.map(|(Name, Digest)| (Name.clone(), Value::String(Digest.clone())))
			.collect(),
	);

	SHA256(&Canonical(&Value::Array(vec![
		Text(MachineVersion),
		Text("services"),
		Text(FactsDigest),
		Text(ServiceGraphVersion),
		TreeValue,
	])))
}

/// The compact per-sides prune view of one validated service graph.
fn Compact(
	Validation: &::ServiceGraph::Result::ServiceGraphResultRow,

	Decisions: &super::Decide::Decisions,

	Root: &Path,
) -> Value {
	let Errors: Vec<Value> = Validation
		.Findings
		.iter()
		.filter(|Finding| Finding.severity == "error")
		.map(|Finding| {
			Object(vec![
				("id", Text(&Finding.id)),
				("message", Text(&Finding.message)),
			])
		})
		.collect();

	let WarningCount = Validation
		.Findings
		.iter()
		.filter(|Finding| Finding.severity != "error")
		.count();

	let Passed =
		!Validation.Findings.iter().any(|Each| Each.severity == "error");

	let Summary = serde_json::to_value(&Validation.Summary)
		.map(Normalize)
		.unwrap_or(Value::Null);

	let Unused: Vec<Value> = Validation
		.Analysis
		.Unused
		.iter()
		.map(|Each| {
			Object(vec![
				("id", Text(&Each.id)),
				("module", Text(&Each.module)),
				("side", Text(&Each.side)),
			])
		})
		.collect();

	let mut SideKeys: BBTreeSet<String> = BBTreeSet::new();

	for Decision in Decisions.Profiles.values() {
		SideKeys.insert(Decision.ReachableSides.join("+"));
	}

	for Variant in Decisions.Variants.values() {
		SideKeys.insert(Variant.Decision.ReachableSides.join("+"));
	}

	let mut BySides: Vec<(String, Value)> = Vec::new();

	for SideKey in &SideKeys {
		let Profile = ::ServiceGraph::Profile::ServiceGraphProfile {
			ReachableSides: {
				let Eliminated: Vec<String> = match SideKey.is_empty() {
					true => Vec::new(),

					false => SideKey.split('+').map(str::to_string).collect(),
				};

				Eliminated
			},
			..Default::default()
		};

		BySides.push((
			SideKey.clone(),
			Value::Array({
				let Eliminated: Vec<Value> =
					::ServiceGraph::ProfileReachability::Fn(
						Validation, &Profile,
					)
					.pruneCandidates
					.iter()
					.map(|Each| {
						Object(vec![
							("id", Text(&Each.id)),
							("module", Text(&Each.module)),
							("side", Text(&Each.side)),
						])
					})
					.collect();

				Eliminated
			}),
		));
	}

	let BySidesValue = Object(
		BySides
			.iter()
			.map(|(Key, Value)| (Key.as_str(), Value.clone()))
			.collect(),
	);

	let DisabledModules: Vec<String> =
		::ServiceGraph::DisableWitnessModules::Const
			.iter()
			.map(|Each| (*Each).to_string())
			.collect();

	let EditorSource = Root
		.join("Dependency")
		.join("Microsoft")
		.join("Dependency")
		.join("Editor")
		.join("src");

	let MissingWitnessModules: Vec<String> = DisabledModules
		.iter()
		.filter(|Each| !EditorSource.join(Each.as_str()).exists())
		.cloned()
		.collect();

	let Impact =
		::ServiceGraph::DisabledImpact::Fn(&Validation.Graph, &DisabledModules);

	let DisabledImpact: Vec<Value> = Impact
		.iter()
		.map(|Each| {
			Object(vec![
				("service", Text(&Each.service)),
				("registrants", Strings(&Each.registrants)),
				("consumersOutside", Strings(&Each.consumersOutside)),
			])
		})
		.collect();

	Object(vec![
		("Ok", Value::Bool(Passed)),
		("Errors", Value::Array(Errors)),
		("WarningCount", Value::from(WarningCount as u64)),
		("Summary", Summary),
		("Unused", Value::Array(Unused)),
		("BySides", BySidesValue),
		("DisabledModules", Strings(&DisabledModules)),
		("MissingWitnessModules", Strings(&MissingWitnessModules)),
		("DisabledImpact", Value::Array(DisabledImpact)),
	])
}

/// Run the services stage, reusing a previous cached result when fresh.
pub fn Analyze(
	Root: &Path,

	Ingested: &super::Ingest::Ingested,

	Decisions: &super::Decide::Decisions,

	Previous: Option<&Value>,
) -> ServicesOutcome {
	let mut TreeDigests: BBTreeMap<String, String> = BBTreeMap::new();

	for Tree in ServiceGraphInputTrees {
		TreeDigests.insert((*Tree).to_string(), TreeContentDigest(Root, Tree));
	}

	TreeDigests.insert(
		ServiceGraphAccessorSource.to_string(),
		FileContentDigest(Root, ServiceGraphAccessorSource),
	);

	let FactsDigest = Ingested
		.Digests
		.get("Element/Rest/Generated/Fact/*")
		.cloned()
		.unwrap_or_default();

	let Key = Stage_Key(&FactsDigest, &TreeDigests);

	if let Some(Previous) = Previous {
		let Recorded = Previous
			.get("Services")
			.and_then(|Each| Each.get("Key"))
			.and_then(Value::as_str);

		if Recorded == Some(Key.as_str()) {
			if let Some(Result) = Previous
				.get("Services")
				.and_then(|Each| Each.get("Result"))
				.filter(|Each| Each.is_object())
			{
				return ServicesOutcome {
					Key,

					Result: Some(Normalize(Result.clone())),

					Error: None,
				};
			}
		}
	}

	let Options = ::ServiceGraph::Options::ServiceGraphOptionsRow {
		Witness: false,
		..Default::default()
	};

	match ::ServiceGraph::Validate::Fn(Root, &Options) {
		Ok(Validation) => {
			ServicesOutcome {
				Key,

				Result: Some(Compact(&Validation, Decisions, Root)),

				Error: None,
			}
		},

		Err(Error) => ServicesOutcome { Key, Result: None, Error: Some(Error) },
	}
}
