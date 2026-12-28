//! # FeatureConformance::Render: deterministic matrix, report and certificate
//!
//! ## Contract
//!
//! - `Matrix_JSON(&Matrix)`: pretty newline-terminated JSON of the typed
//!   matrix.
//! - `Report(&Matrix)`: deterministic Markdown report: summary counts, flavor
//!   coverage, the feature/capability availability table (Legacy and Reactor
//!   columns per flavor), omission policy counts, parity counts, regressions
//!   and error findings.
//! - `Stamp` / `Stamp_Provenance`: fill the canonical `Land.Certificate/1`
//!   provenance fields (`Generator`, `Regen`, `Policy`, `Inputs`, `Outputs`,
//!   `Invariants`, `Findings`, `Metadata`) from the typed matrix so
//!   `Outcome.Certificate` equals the committed certificate.
//! - `Certificate_JSON(Root, Matrix)` / `Artifacts(Input, Output)`: the
//!   canonical certificate document keyed by the engine's `Key_Of::<Domain>`
//!   and the three generated artifacts (`ConformanceMatrix.json`, `Report.md`,
//!   `Certificate.json`).
//!
//! ## Limits
//!
//! - Rendering only; writes happen through `Hosted::Derivation::Machine::Emit`
//!   (or the explicit `--AcceptBaseline` baseline writer).
//! - No timestamps or absolute paths in any artifact.

use std::{collections::BTreeMap, fmt::Write as _};

use super::{
	Contract,
	Model::{CellRow, Flavor, Matrix, Plan},
};

/// Pretty JSON of the matrix, newline-terminated.
///
/// # Errors
///
/// Returns a message when the matrix cannot be serialised.
pub fn Matrix_JSON(Matrix:&Matrix) -> Result<String, String> {
	let Text = serde_json::to_string_pretty(Matrix)
		.map_err(|Cause| format!("feature conformance matrix json: {Cause}"))?;

	Ok(format!("{Text}\n"))
}

fn Mark(Cell:&CellRow) -> &'static str {
	if Cell.Profiles == 0 {
		"·"
	} else if Cell.Available == Cell.Profiles {
		"✓"
	} else if Cell.Available == 0 {
		"·"
	} else {
		"~"
	}
}

/// Deterministic Markdown report of the conformance matrix.
pub fn Report(Matrix:&Matrix) -> String {
	let mut Out = String::new();

	let _ = writeln!(
		Out,
		"{}",
		Hosted::Provenance::Markdown::Versioned::Fn(
			Contract::Generator,
			Contract::Version
		)
	);

	let _ = writeln!(Out, "<!-- Regenerate: {} -->", Contract::Regen);

	let _ = writeln!(Out);

	let _ = writeln!(Out, "# Feature conformance matrix");

	let _ = writeln!(Out);

	let _ = writeln!(
		Out,
		"Domain `{}`, version `{}`, digest `{}`.",
		Matrix.Domain, Matrix.Version, Matrix.Digest
	);

	let _ = writeln!(Out);

	let _ = writeln!(
		Out,
		"> Classification note: `Electron` is the legacy Electron-compat shim flavor on Tauri. The four Electron-labeled profiles are Tauri-built Mountain packages; Wind installs Electron globals over Tauri, Rest polyfills `ipcRenderer`/`process`, and Sky's Electron layout uses Tauri events. No profile runs Electron."
	);

	let _ = writeln!(Out);

	let _ = writeln!(Out, "## Summary");

	let _ = writeln!(Out);

	let _ = writeln!(Out, "| Measure | Count |");

	let _ = writeln!(Out, "|---|---:|");

	for (Label, Value) in [
		("Profiles", Matrix.Counts.Profiles),
		("Features", Matrix.Counts.Features),
		("Capabilities", Matrix.Counts.Capabilities),
		("Plan x flavor cells", Matrix.Counts.Cells),
		("Profile assignments", Matrix.Counts.Assignments),
		("Available assignments", Matrix.Counts.Available),
		("Unavailable assignments", Matrix.Counts.Unavailable),
		("Default assignments", Matrix.Counts.Default),
		("Opt-in assignments", Matrix.Counts.OptIn),
		("Omission rows", Matrix.Counts.Omissions),
		("Unclassified omissions", Matrix.Counts.Unclassified),
		("Regressions", Matrix.Counts.Regressions),
		("Error findings", Matrix.Counts.Errors),
		("Warning findings", Matrix.Counts.Warnings),
	] {
		let _ = writeln!(Out, "| {Label} | {Value} |");
	}

	let _ = writeln!(Out);

	let _ = writeln!(Out, "## Invariants");

	let _ = writeln!(Out);

	let _ = writeln!(Out, "| Invariant | Ok | Detail |");

	let _ = writeln!(Out, "|---|:---:|---|");

	for Each in &Matrix.Invariants {
		let _ = writeln!(
			Out,
			"| {} | {} | {} |",
			Each.ID,
			if Each.Ok { "yes" } else { "NO" },
			Each.Detail.replace('|', "\\|").replace('\n', " ")
		);
	}

	let _ = writeln!(Out);

	let _ = writeln!(Out, "## Flavor coverage");

	let _ = writeln!(Out);

	let _ = writeln!(
		Out,
		"| Flavor | Legacy profiles | Reactor profiles | Legacy features on | Reactor features on | Legacy capabilities | Reactor capabilities |"
	);

	let _ = writeln!(Out, "|---|---:|---:|---:|---:|---:|---:|");

	for Flavor in Flavor::All() {
		let Profiles = |Plan:Plan| {
			Matrix
				.Profiles
				.iter()
				.filter(|Each| Each.Plan == Plan && Each.Flavor == Flavor)
				.count()
		};

		let Features_On = |Plan:Plan| {
			Matrix
				.Features
				.iter()
				.filter(|Row| {
					Row.Cells.iter().any(|Cell| {
						Cell.Plan == Plan
							&& Cell.Flavor == Flavor
							&& Cell.Available > 0
					})
				})
				.count()
		};

		let Capabilities_On = |Plan:Plan| {
			Matrix
				.Capabilities
				.iter()
				.filter(|Row| {
					Row.Cells.iter().any(|Cell| {
						Cell.Plan == Plan
							&& Cell.Flavor == Flavor
							&& Cell.Available > 0
					})
				})
				.count()
		};

		let _ = writeln!(
			Out,
			"| {} | {} | {} | {} | {} | {} | {} |",
			Flavor.Label(),
			Profiles(Plan::Legacy),
			Profiles(Plan::Reactor),
			Features_On(Plan::Legacy),
			Features_On(Plan::Reactor),
			Capabilities_On(Plan::Legacy),
			Capabilities_On(Plan::Reactor)
		);
	}

	let _ = writeln!(Out);

	let _ = writeln!(Out, "## Feature availability");

	let _ = writeln!(Out);

	let _ = writeln!(
		Out,
		"Legend: ✓ available in every profile of the plan x flavor; ~ partial; · unavailable. Flavor order: {}.",
		Flavor::All()
			.iter()
			.map(|Each| Each.Label())
			.collect::<Vec<_>>()
			.join(", ")
	);

	let _ = writeln!(Out);

	let _ = writeln!(
		Out,
		"| Feature | Owner | Strategy | Policy | Legacy | Reactor |"
	);

	let _ = writeln!(Out, "|---|---|---|---|---|---|");

	for Row in &Matrix.Features {
		let Vector = |Plan:Plan| -> String {
			let Marks:Vec<&str> = Flavor::All()
				.iter()
				.map(|Flavor| {
					Row.Cells
						.iter()
						.find(|Cell| {
							Cell.Plan == Plan && Cell.Flavor == *Flavor
						})
						.map(Mark)
						.unwrap_or("?")
				})
				.collect();

			Marks.join(" ")
		};

		let _ = writeln!(
			Out,
			"| {} | {} | {} | {} | {} | {} |",
			Row.Key,
			Row.Owner,
			Row.Strategy,
			Row.Policy,
			Vector(Plan::Legacy),
			Vector(Plan::Reactor)
		);
	}

	let _ = writeln!(Out);

	let _ = writeln!(Out, "## Capability availability");

	let _ = writeln!(Out);

	let _ =
		writeln!(Out, "| Capability | Strategy | Default | Legacy | Reactor |");

	let _ = writeln!(Out, "|---|---|---|---|---|");

	for Row in &Matrix.Capabilities {
		let Vector = |Plan:Plan| -> String {
			Flavor::All()
				.iter()
				.map(|Flavor| {
					Row.Cells
						.iter()
						.find(|Cell| {
							Cell.Plan == Plan && Cell.Flavor == *Flavor
						})
						.map(Mark)
						.unwrap_or("?")
				})
				.collect::<Vec<_>>()
				.join(" ")
		};

		let _ = writeln!(
			Out,
			"| {} | {} | {} | {} | {} |",
			Row.Key,
			Row.Strategy,
			Row.Default,
			Vector(Plan::Legacy),
			Vector(Plan::Reactor)
		);
	}

	let _ = writeln!(Out);

	let _ = writeln!(Out, "## Omission policy");

	let _ = writeln!(Out);

	let mut Policy_Counts:BTreeMap<&str, usize> = BTreeMap::new();

	for Each in &Matrix.Omissions {
		*Policy_Counts.entry(Each.Policy.as_str()).or_insert(0) += 1;
	}

	let _ = writeln!(Out, "| Omission policy | Cells |");

	let _ = writeln!(Out, "|---|---:|");

	for (Policy, Count) in &Policy_Counts {
		let _ = writeln!(Out, "| {Policy} | {Count} |");
	}

	let _ = writeln!(Out);

	let mut Noted:Vec<String> = Matrix
		.Omissions
		.iter()
		.filter(|Each| Each.Policy != Contract::Omission_NotApplicable)
		.map(|Each| {
			format!(
				"- {} `{}` — {} / {}: **{}** ({})",
				Each.Kind,
				Each.ID,
				Each.Plan.Label(),
				Each.Flavor.Label(),
				Each.Policy,
				Each.Reason
			)
		})
		.collect();

	Noted.sort();

	if !Noted.is_empty() {
		let _ = writeln!(Out, "Non-NotApplicable omissions:");

		let _ = writeln!(Out);

		for Line in Noted {
			let _ = writeln!(Out, "{Line}");
		}

		let _ = writeln!(Out);
	}

	let _ = writeln!(Out, "## Parity");

	let _ = writeln!(Out);

	let mut Status_Counts:BTreeMap<&str, usize> = BTreeMap::new();

	for Each in &Matrix.Parity {
		*Status_Counts.entry(Each.Status.as_str()).or_insert(0) += 1;
	}

	let _ = writeln!(Out, "| Parity status | Rows |");

	let _ = writeln!(Out, "|---|---:|");

	for (Status, Count) in &Status_Counts {
		let _ = writeln!(Out, "| {Status} | {Count} |");
	}

	let _ = writeln!(Out);

	let Parity_Errors:Vec<String> = Matrix
		.Parity
		.iter()
		.filter(|Each| {
			matches!(
				Each.Status.as_str(),
				Contract::Parity_ReactorDropped
					| Contract::Parity_LegacyDropped
					| Contract::Parity_DeclaredUnavailable
					| Contract::Parity_Unclassified
			)
		})
		.map(|Each| {
			format!(
				"- {} `{}` {}: {} (Legacy={}, Reactor={})",
				Each.Kind,
				Each.ID,
				Each.Flavor.Label(),
				Each.Status,
				Each.Legacy,
				Each.Reactor
			)
		})
		.collect();

	if !Parity_Errors.is_empty() {
		let _ = writeln!(Out, "Parity failures:");

		let _ = writeln!(Out);

		for Line in Parity_Errors {
			let _ = writeln!(Out, "{Line}");
		}

		let _ = writeln!(Out);
	}

	let _ = writeln!(Out, "## Regressions");

	let _ = writeln!(Out);

	if Matrix.Regressions.is_empty() {
		let _ = writeln!(
			Out,
			"No behavior-loss regression against the accepted baseline."
		);
	} else {
		let _ = writeln!(
			Out,
			"| Kind | ID | Plan | Flavor | Baseline | Current | Status |"
		);

		let _ = writeln!(Out, "|---|---|---|---|---|---|---|");

		for Each in &Matrix.Regressions {
			let _ = writeln!(
				Out,
				"| {} | {} | {} | {} | {} | {} | {} |",
				Each.Kind,
				Each.ID,
				Each.Plan.Label(),
				Each.Flavor.Label(),
				Each.Baseline,
				Each.Current,
				Each.Status
			);
		}
	}

	let _ = writeln!(Out);

	let _ = writeln!(Out, "## Findings");

	let _ = writeln!(Out);

	if Matrix.Findings.is_empty() {
		let _ = writeln!(Out, "No findings.");
	} else {
		let mut Codes:BTreeMap<(&str, &str), usize> = BTreeMap::new();

		for Each in &Matrix.Findings {
			*Codes
				.entry((Each.Severity.as_str(), Each.Code.as_str()))
				.or_insert(0) += 1;
		}

		let _ = writeln!(Out, "| Severity | Code | Count |");

		let _ = writeln!(Out, "|---|---|---:|");

		for ((Severity, Code), Count) in &Codes {
			let _ = writeln!(Out, "| {Severity} | {Code} | {Count} |");
		}

		let _ = writeln!(Out);

		for Each in &Matrix.Findings {
			let _ = writeln!(
				Out,
				"- **{}** `{}` [{}] {}",
				Each.Severity, Each.Code, Each.Subject, Each.Message
			);
		}
	}

	let _ = writeln!(Out);

	// The full per-profile matrix lives in the JSON artifact.
	Out
}

fn Missing(Path:&str) -> Hosted::Certificate::DigestRow {
	Hosted::Certificate::DigestRow {
		Path:Path.to_string(),

		Kind:String::from("Missing"),

		SHA256:String::new(),

		Bytes:0,

		Policy:String::new(),
	}
}

/// Fill the canonical `Land.Certificate/1` provenance fields from the matrix.
pub fn Stamp(
	Input:&super::Derive::Input,

	Matrix:&Matrix,

	Outputs:&[(&str, &str)],

	Certificate:&mut Hosted::Derivation::Certificate,
) {
	use Hosted::Certificate::{DigestRow, Invariant};

	Certificate.Generator = String::from(Contract::Generator);

	Certificate.Regen = String::from(Contract::Regen);

	Certificate.Policy = String::from("CheckedIn");

	let mut Inputs:Vec<DigestRow> = Vec::new();

	for Relative in Contract::FingerprintFiles {
		Inputs.push(
			DigestRow::From_File(&Input.Root, Relative)
				.unwrap_or_else(|_| Missing(Relative)),
		);
	}

	for Relative in Contract::FingerprintDirectories {
		let Files = super::Contract::Directory_Files(&Input.Root, Relative)
			.unwrap_or_default();

		for File in Files {
			Inputs.push(
				DigestRow::From_File(&Input.Root, &File)
					.unwrap_or_else(|_| Missing(&File)),
			);
		}
	}

	Certificate.Inputs = Inputs;

	Certificate.Outputs = Outputs
		.iter()
		.map(|(Path, Text)| {
			DigestRow::From_Text(Path, Text).With_Policy("CheckedIn")
		})
		.collect();

	Certificate.Invariants = Matrix
		.Invariants
		.iter()
		.map(|Each| {
			Invariant {
				ID:Each.ID.clone(),
				Ok:Each.Ok,
				Detail:Each.Detail.clone(),
			}
		})
		.collect();

	Certificate.Findings = Matrix
		.Findings
		.iter()
		.map(|Each| {
			let Severity = match Each.Severity.as_str() {
				"Error" => Hosted::Derivation::Severity::Error,

				"Warning" => Hosted::Derivation::Severity::Warning,

				_ => Hosted::Derivation::Severity::Note,
			};

			Hosted::Derivation::Finding::New(
				Contract::DomainID,
				Severity,
				Each.Code.as_str(),
				Each.Message.as_str(),
				Some(Each.Subject.as_str()),
			)
		})
		.collect();

	let mut Metadata = BTreeMap::new();

	Metadata.insert(
		String::from("OutputSchema"),
		serde_json::Value::String(Matrix.Schema.clone()),
	);

	Metadata.insert(
		String::from("Digest"),
		serde_json::Value::String(Matrix.Digest.clone()),
	);

	Metadata.insert(String::from("Ok"), serde_json::Value::Bool(Matrix.Ok()));

	Metadata.insert(
		String::from("Counts"),
		serde_json::to_value(&Matrix.Counts).unwrap_or(serde_json::Value::Null),
	);

	Metadata.insert(
		String::from("InvariantFailures"),
		serde_json::Value::from(
			Matrix.Invariants.iter().filter(|Each| !Each.Ok).count() as u64,
		),
	);

	Certificate.Metadata = Metadata;
}

/// Render the canonical `Land.Certificate/1` document for one derived matrix.
///
/// # Errors
///
/// Returns a message when the input key cannot be computed or the certificate
/// cannot be serialised.
pub fn Certificate_JSON(
	Root:&std::path::Path,

	Matrix:&Matrix,
) -> Result<String, String> {
	let Input = super::Derive::Input::New(Root);

	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<super::Derive::Domain>(&Input)
		.map_err(|Why| format!("feature conformance certificate key: {Why}"))?;

	let Matrix_Text = Matrix_JSON(Matrix)?;

	let Report_Text = Report(Matrix);

	let mut Certificate = Hosted::Derivation::Certificate {
		Schema:Hosted::Certificate::Schema.to_string(),

		Machine:Hosted::Derivation::MachineVersion.to_string(),

		Domain:Contract::DomainID.to_string(),

		Generator:String::new(),

		Version:Contract::Version.to_string(),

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

		Metadata:BTreeMap::new(),
	};

	Stamp(
		&Input,
		Matrix,
		&[
			(Contract::MatrixPath, Matrix_Text.as_str()),
			(Contract::ReportPath, Report_Text.as_str()),
		],
		&mut Certificate,
	);

	Hosted::Certificate::JSON(&Certificate)
		.map_err(|Cause| format!("feature conformance certificate: {Cause}"))
}

/// Fill the engine certificate with the same fields as the committed one.
pub fn Stamp_Provenance(
	Input:&super::Derive::Input,

	Matrix:&Matrix,

	Certificate:&mut Hosted::Derivation::Certificate,
) {
	let Matrix_Text = Matrix_JSON(Matrix).unwrap_or_default();

	let Report_Text = Report(Matrix);

	Stamp(
		Input,
		Matrix,
		&[
			(Contract::MatrixPath, Matrix_Text.as_str()),
			(Contract::ReportPath, Report_Text.as_str()),
		],
		Certificate,
	);
}

/// Build the generated matrix, report and certificate under `Input.Root`.
pub fn Artifacts(
	Input:&super::Derive::Input,

	Output:&Matrix,
) -> Vec<Hosted::Derivation::Artifact> {
	let Matrix_Text =
		Matrix_JSON(Output).unwrap_or_else(|_| String::from("{}\n"));

	let Report_Text = Report(Output);

	let Certificate_Text = Certificate_JSON(&Input.Root, Output)
		.unwrap_or_else(|_| String::from("{}\n"));

	vec![
		Hosted::Derivation::Artifact::New(
			Input.Root.join(Contract::MatrixPath),
			Matrix_Text,
		),
		Hosted::Derivation::Artifact::New(
			Input.Root.join(Contract::ReportPath),
			Report_Text,
		),
		Hosted::Derivation::Artifact::New(
			Input.Root.join(Contract::CertificatePath),
			Certificate_Text,
		),
	]
}
