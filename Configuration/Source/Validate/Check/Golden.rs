//! # Validate::Check::Golden: byte-exact golden snapshot of generated artifacts
//!
//! ## Contract
//!
//! - `Collect_Artifacts`: SHA-256 and byte length for every file under
//!   `.config/land/generated`, excluding the `knowledge-dce/` subtree owned by
//!   the knowledge-DCE machine.
//! - `Run`: compares the current digest map with
//!   `Element/Maintain/Configuration/Validate/Golden/GeneratedArtifacts.json`
//!   (set differences and per-file SHA-256 drift), or rewrites the snapshot
//!   when `--Update` is set.
//! - `MUST` report every changed artifact (first 40 individually, then a count)
//!   and never stop at the first difference.
//! - `MUST NOT` write unless `Options.Update` is true; `--Update` is the only
//!   write in this validator.
//!
//! ## Limits
//!
//! - Semantic agreement between profiles, presets and descriptors is owned by
//!   `Validate::Check::Profiles`; this validator only detects byte drift.
//! - `knowledge-dce/` is excluded because its own `Certificate`/`Plan` digests
//!   are the freshness mechanism.

use crate::Validate::{
	Options,
	Report,
	Repository::{
		Diff_Sets,
		Is_File,
		Read_JSON,
		Read_Text,
		Relative_To,
		SHA256_File,
		Sample,
		Walk,
		Walk_Options,
		Write_JSON,
	},
};

/// Relative path of the golden snapshot inside the repository.
pub const Golden_Relative:&str =
	"Element/Maintain/Configuration/Validate/Golden/GeneratedArtifacts.json";

/// Relative directory whose every file is snapshotted.
pub const Artifact_Relative:&str =
	Common::Profile::Layout::Build::GeneratedDirectory::Const;

/// Subtrees owned by another freshness mechanism.
const Excluded_Prefixes:&[&str] = &[".config/land/generated/knowledge-dce/"];

/// One snapshotted artifact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifact {

	/// Byte length.
	pub Bytes:u64,

	/// Lowercase SHA-256 hex.
	pub SHA256:String,
}

/// Collect the current artifact digest map, keyed by repository-relative
/// forward-slash path.
pub fn Collect_Artifacts(
	Root:&std::path::Path,
) -> Result<std::collections::BTreeMap<String, Artifact>, String> {

	let Directory = Root.join(Artifact_Relative);

	let mut Artifacts:std::collections::BTreeMap<String, Artifact> =
		std::collections::BTreeMap::new();

	let Options = Walk_Options {
		Extensions:None,

		Ignore_Dirs:&[],

		Ignore_File:None,

		Max_Bytes:None,
	};

	for File in Walk(&Directory, &Options) {
		let Relative = Relative_To(Root, &File);

		if Excluded_Prefixes.iter().any(|Prefix| Relative.starts_with(Prefix)) {
			continue;
		}

		let Bytes = std::fs::metadata(&File)
			.map_err(|Error| format!("{}: {Error}", File.display()))?
			.len();

		let SHA256 = SHA256_File(&File)?;

		Artifacts.insert(Relative, Artifact { Bytes, SHA256 });
	}

	Ok(Artifacts)
}

/// Run the golden snapshot check; returns a report.
pub fn Run(Options:&Options::Struct) -> Report::Report {

	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("golden");

	let Golden_Path = Root.join(Golden_Relative);

	let Artifacts = match Collect_Artifacts(&Root) {
		Ok(Artifacts) => Artifacts,

		Err(Error) => {
			Report.Error("collect generated artifacts", &Error);

			return Report;
		},
	};

	let Names:Vec<String> = Artifacts.keys().cloned().collect();

	if Options.Update {
		let mut Artifact_JSON = serde_json::Map::new();

		for (Name, Artifact) in &Artifacts {
			Artifact_JSON.insert(
				Name.clone(),

				serde_json::json!({
					"bytes": Artifact.Bytes,
					"sha256": Artifact.SHA256,
				}),
			);
		}

		let Value = serde_json::json!({
			"Artifacts": Artifact_JSON,
			"GeneratedBy": "Maintain Validate --Update",
			"Note": "SHA-256 of every file under .config/land/generated. Regenerate only after an intentional generator/source change and review the diff.",
			"Schema": 1,
		});

		match Write_JSON(&Golden_Path, &Value) {
			Ok(()) => {
				Report.Info(
					"golden updated",

					&format!(
						"{} artifact(s) -> {Golden_Relative}",

						Names.len()
					),
				)
			},

			Err(Error) => Report.Error("write golden snapshot", &Error),
		}

		return Report;
	}

	if !Is_File(&Golden_Path) {
		Report.Error(
			"golden snapshot exists",

			&format!(
				"{Golden_Relative} is missing; run: Maintain Validate --Only golden --Update"
			),
		);

		return Report;
	}

	let Parsed = match Read_JSON(&Golden_Path) {
		Ok(Value) => Value,

		Err(Error) => {
			Report.Error("parse golden snapshot", &Error);

			return Report;
		},
	};

	let Expected =
		match Parsed.get("Artifacts").and_then(serde_json::Value::as_object) {
			Some(Expected) => Expected.clone(),

			None => serde_json::Map::new(),
		};

	let Expected_Names:Vec<String> = {
		let mut Keys:Vec<String> = Expected.keys().cloned().collect();

		Keys.sort();

		Keys
	};

	let Diff = Diff_Sets(&Expected_Names, &Names);

	Report.Check(
		"generated artifact set matches the golden snapshot",

		Diff.Missing.is_empty() && Diff.Extra.is_empty(),

		&format!(
			"missing=[{}] extra=[{}]",

			Sample(&Diff.Missing, 8),

			Sample(&Diff.Extra, 8)
		),
	);

	let mut Changed:Vec<String> = Vec::new();

	for Relative in &Expected_Names {
		let Some(Current) = Artifacts.get(Relative) else {
			continue;
		};

		let Expected_Hash = Expected
			.get(Relative)
			.and_then(|Each| Each.get("sha256"))
			.and_then(serde_json::Value::as_str)
			.unwrap_or("");

		if Current.SHA256 != Expected_Hash {
			Changed.push(Relative.clone());
		}
	}

	if Changed.is_empty() {
		Report.Pass(
			&format!(
				"all {} generated artifacts match their golden SHA-256",

				Names.len()
			),

			"",
		);
	} else {
		for Relative in Changed.iter().take(40) {
			let Expected_Hash = Expected
				.get(Relative)
				.and_then(|Each| Each.get("sha256"))
				.and_then(serde_json::Value::as_str)
				.unwrap_or("undefined");

			let Found = Artifacts
				.get(Relative)
				.map(|Each| Each.SHA256.as_str())
				.unwrap_or("undefined");

			Report.Error(
				"generated artifact drifted from golden",

				&format!("{Relative}: expected {Expected_Hash}, found {Found}"),
			);
		}

		if Changed.len() > 40 {
			Report.Error(
				"generated artifact drift",

				&format!("… +{} more", Changed.len() - 40),
			);
		}

		Report.Info(
			"update mechanism",

			"after an intentional regeneration run: Maintain Validate --Only golden --Update",
		);
	}

	Report.Info(
		"inventory",

		&format!("{} artifact(s) tracked in {Golden_Relative}", Names.len()),
	);

	Report
}
