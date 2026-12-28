//! # Validate::Check::Knowledge_DCE_Parity: artifact parity for the knowledge-DCE plan
//!
//! ## Contract
//!
//! - `Run(Options) -> Report`: the `knowledge-dce` validator is a thin adapter
//!   over the one `crate::KnowledgeDCE` machine; it owns no second decision
//!   validator, no second parser and no copied invariant list.
//! - `MUST` recompute the machine in memory (`KnowledgeDCE::Run::Fn(Root,
//!   Options{Write:false, Services:true})`) and report the single
//!   `KnowledgeDCE::Validate::Fn` invariant set.
//! - `MUST` cross-check the on-disk artifacts against that recomputation:
//!   Plan/Certificate/State/RouteDispatch bytes, the digest chain (`PlanDigest
//!   = sha256(Plan.json)`, `State.CertificateDigest =
//!   sha256(Certificate.json)`, stage keys), `Certificate.Inputs` direct
//!   SHA-256 values against the files on disk, and `Certificate.Counts`.
//! - `MUST NOT` write; the knowledge-DCE machine is the only writer.
//! - Skips cleanly (info) when both machine artifacts are absent.
//!
//! ## Limits
//!
//! - The recomputation reuses the `State.json` services cache when its
//!   content-addressed key matches; otherwise it runs the Rust service graph.
//! - Glob/directory digests in `Certificate.Inputs` are covered by comparing
//!   the whole `Certificate.json` with the recomputed certificate, not by
//!   re-walking the trees here.
//!
//! Because: the machine already derives every profile/variant decision and the
//! seventeen invariants; a second implementation in the validator would drift
//! from the generator it is meant to check.

use crate::Validate::{
	Options,
	Report,
	Repository::{Is_File, Read_JSON, Read_Text, SHA256_File},
};

const Base_Relative:&str = ".config/land/generated/knowledge-dce";

const Route_Dispatch_Relative:&str = "Element/Wind/Source/Service/TauriMainProcessService/Tier/Generated/RouteDispatch.ts";

/// Read a JSON string field.
fn Text_At<'a>(Value:Option<&'a serde_json::Value>, Key:&str) -> &'a str {
	Value
		.and_then(|Each| Each.get(Key))
		.and_then(serde_json::Value::as_str)
		.unwrap_or("")
}

/// The digest of a string value (the machine's canonical text digest).
fn Digest(Text:&str) -> String { crate::KnowledgeDCE::JSON::SHA256(Text) }

/// Run the knowledge-DCE parity checks; returns a report.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("knowledge-dce");

	let Directory = Root.join(Base_Relative);

	let Plan_Path = Directory.join("Plan.json");

	let Certificate_Path = Directory.join("Certificate.json");

	if !Is_File(&Plan_Path) && !Is_File(&Certificate_Path) {
		Report.Info(
			"knowledge-DCE artifacts",
			&format!(
				"{Base_Relative}/{{Plan,Certificate}}.json not present yet; skipped"
			),
		);

		return Report;
	}

	if !Is_File(&Plan_Path) || !Is_File(&Certificate_Path) {
		Report.Error(
			"knowledge-DCE artifacts complete",
			&format!(
				"{Base_Relative}: Plan.json and Certificate.json must both exist"
			),
		);

		return Report;
	}

	let Plan_Text = match Read_Text(&Plan_Path) {
		Ok(Text) => Text,

		Err(Error) => {
			Report.Error("read knowledge-dce/Plan.json", &Error);

			return Report;
		},
	};

	let Cert_Text = match Read_Text(&Certificate_Path) {
		Ok(Text) => Text,

		Err(Error) => {
			Report.Error("read knowledge-dce/Certificate.json", &Error);

			return Report;
		},
	};

	let Plan = match serde_json::from_str::<serde_json::Value>(&Plan_Text) {
		Ok(Value) => Value,

		Err(Error) => {
			Report.Error("parse knowledge-dce/Plan.json", &Error.to_string());

			return Report;
		},
	};

	let Cert = match serde_json::from_str::<serde_json::Value>(&Cert_Text) {
		Ok(Value) => Value,

		Err(Error) => {
			Report.Error(
				"parse knowledge-dce/Certificate.json",
				&Error.to_string(),
			);

			return Report;
		},
	};

	let State_Path = Directory.join("State.json");

	let State = match Is_File(&State_Path) {
		true => {
			match Read_JSON(&State_Path) {
				Ok(Value) => Some(Value),

				Err(Error) => {
					Report.Error("parse knowledge-dce/State.json", &Error);

					None
				},
			}
		},

		false => {
			Report.Info(
				"knowledge-dce/State.json",
				"not present; cache metadata check skipped",
			);

			None
		},
	};

	// ---- One machine, one validator ---------------------------------------

	let Recomputed = match crate::KnowledgeDCE::Run::Fn(
		&Root,
		&crate::KnowledgeDCE::Run::Options { Write:false, Services:true },
	) {
		Ok(Outcome) => Outcome,

		Err(Error) => {
			Report.Error("knowledge-DCE recompute", &Error);

			return Report;
		},
	};

	let Failed:Vec<String> = Recomputed
		.Invariants
		.iter()
		.filter(|Each| !Each.Ok)
		.map(|Each| format!("{}: {}", Each.ID, Each.Detail))
		.collect();

	Report.Check(
		"every recomputed KnowledgeDCE invariant is Ok",
		Failed.is_empty(),
		&match Failed.is_empty() {
			true => format!("invariants={}", Recomputed.Invariants.len()),

			false => Failed.join(" | "),
		},
	);

	let Recomputed_Invariants = serde_json::Value::Array(
		Recomputed.Invariants.iter().map(|Each| Each.JSON()).collect(),
	);

	let Cert_Invariants =
		Cert.get("Invariants").cloned().unwrap_or(serde_json::Value::Null);

	Report.Check(
		"Certificate.Invariants equal the recomputed invariants",
		Cert_Invariants == Recomputed_Invariants,
		&format!(
			"certificate={} recomputed={}",
			Cert_Invariants, Recomputed_Invariants
		),
	);

	// ---- Version and digest chain -----------------------------------------

	let Version = Text_At(Some(&Recomputed.Certificate), "Version").to_string();

	let Plan_Version = Text_At(Some(&Plan), "Version");

	let Cert_Version = Text_At(Some(&Cert), "Version");

	Report.Check(
		"Plan.Version and Certificate.Version equal the machine version",
		Plan_Version == Version.as_str() && Cert_Version == Version.as_str(),
		&format!(
			"plan='{Plan_Version}' certificate='{Cert_Version}' machine='{Version}'"
		),
	);

	let Plan_Bytes_Digest = SHA256_File(&Plan_Path).unwrap_or_default();

	let Cert_Bytes_Digest = SHA256_File(&Certificate_Path).unwrap_or_default();

	let Plan_Digest = Cert
		.get("Metadata")
		.and_then(|Each| Each.get("PlanDigest"))
		.and_then(serde_json::Value::as_str)
		.unwrap_or("")
		.to_string();

	let Plan_Stage_Digest = Cert
		.get("Stages")
		.and_then(serde_json::Value::as_array)
		.and_then(|Stages| {
			Stages.iter().find(|Each| Text_At(Some(Each), "Name") == "plan")
		})
		.map(|Each| Text_At(Some(Each), "Digest").to_string())
		.unwrap_or_default();

	Report.Check(
		"Certificate.PlanDigest equals sha256 of Plan.json bytes",
		Plan_Digest == Plan_Bytes_Digest,
		&format!("certificate={Plan_Digest} actual={Plan_Bytes_Digest}"),
	);

	Report.Check(
		"Certificate.PlanDigest equals the plan stage digest",
		!Plan_Stage_Digest.is_empty() && Plan_Stage_Digest == Plan_Digest,
		&format!("planDigest={Plan_Digest} stage={Plan_Stage_Digest}"),
	);

	// ---- Artifact parity against the recomputation ------------------------

	let Recomputed_Plan_Digest = Digest(&Recomputed.Texts.Plan);

	let Recomputed_Cert_Digest = Digest(&Recomputed.Texts.Certificate);

	Report.Check(
		"Plan.json equals the recomputed plan",
		Plan_Text == Recomputed.Texts.Plan,
		&format!(
			"on-disk={Plan_Bytes_Digest} recomputed={Recomputed_Plan_Digest}"
		),
	);

	Report.Check(
		"Certificate.json equals the recomputed certificate",
		Cert_Text == Recomputed.Texts.Certificate,
		&format!(
			"on-disk={Cert_Bytes_Digest} recomputed={Recomputed_Cert_Digest}"
		),
	);

	if let Some(State) = &State {
		let State_Text = Read_Text(&State_Path).unwrap_or_default();

		let State_Problems = [
			(
				Text_At(Some(State), "PlanDigest") != Plan_Digest.as_str(),
				format!(
					"PlanDigest state={} certificate={Plan_Digest}",
					Text_At(Some(State), "PlanDigest")
				),
			),
			(
				Text_At(Some(State), "CertificateDigest")
					!= Cert_Bytes_Digest.as_str(),
				format!(
					"CertificateDigest state={} actual={Cert_Bytes_Digest}",
					Text_At(Some(State), "CertificateDigest")
				),
			),
			(
				Text_At(Some(State), "Version") != Cert_Version,
				format!(
					"Version state={} certificate={Cert_Version}",
					Text_At(Some(State), "Version")
				),
			),
			(
				State_Text != Recomputed.Texts.State,
				format!(
					"State.json bytes differ from the recomputed state (on-disk={} recomputed={})",
					Digest(&State_Text),
					Digest(&Recomputed.Texts.State)
				),
			),
		];

		let mut Stage_Problems:Vec<String> = Vec::new();

		let Recorded = State
			.get("Stages")
			.and_then(serde_json::Value::as_array)
			.cloned()
			.unwrap_or_default();

		for Stage in &Recomputed.Stages {
			let Key = Recorded
				.iter()
				.find(|Each| Text_At(Some(Each), "Name") == Stage.Name.as_str())
				.map(|Each| Text_At(Some(Each), "Key").to_string());

			if Key.as_deref() != Some(Stage.Key.as_str()) {
				Stage_Problems.push(format!(
					"stage '{}' recorded {} != recomputed {}",
					Stage.Name,
					Key.as_deref().unwrap_or("<none>"),
					Stage.Key
				));
			}
		}

		let mut Problems:Vec<String> = State_Problems
			.into_iter()
			.filter(|(Bad, _)| *Bad)
			.map(|(_, Text)| Text)
			.collect();

		Problems.extend(Stage_Problems);

		Report.Check(
			"State.json cache metadata agrees with Certificate.json and the recomputed stages",

			Problems.is_empty(),

			&Problems.join("; "),
		);
	}

	let Route_Path = Root.join(Route_Dispatch_Relative);

	let Route_Text = Read_Text(&Route_Path).ok();

	Report.Check(
		"RouteDispatch.ts equals the recomputed helper",
		Route_Text.as_deref() == Some(Recomputed.Texts.RouteDispatch.as_str()),
		&match &Route_Text {
			Some(Text) => {
				format!(
					"on-disk={} recomputed={}",
					Digest(Text),
					Digest(&Recomputed.Texts.RouteDispatch)
				)
			},

			None => format!("{Route_Dispatch_Relative} is missing"),
		},
	);

	// ---- Certificate.Inputs direct freshness ------------------------------

	let Inputs = Cert
		.get("Inputs")
		.and_then(serde_json::Value::as_array)
		.cloned()
		.unwrap_or_default();

	let mut Stale_Inputs:Vec<String> = Vec::new();

	let mut Direct_Inputs = 0usize;

	let mut Glob_Inputs = 0usize;

	for Row in &Inputs {
		let Relative = Text_At(Some(Row), "Path");

		let Kind = Text_At(Some(Row), "Kind");

		if Kind == "Glob" || Relative.contains('*') {
			Glob_Inputs += 1;

			continue;
		}

		Direct_Inputs += 1;

		let Expected = Text_At(Some(Row), "SHA256").to_lowercase();

		match SHA256_File(&Root.join(Relative)) {
			Ok(Actual) => {
				if Actual != Expected {
					Stale_Inputs.push(format!(
						"{Relative}: certificate {Expected} != actual {Actual}"
					));
				}
			},

			Err(_) => Stale_Inputs.push(format!("{Relative}: missing")),
		}
	}

	Report.Check(
		"Certificate.Inputs direct SHA-256 values match the files on disk",
		Stale_Inputs.is_empty(),
		&format!(
			"direct={Direct_Inputs} globs={Glob_Inputs} stale=[{}]",
			Stale_Inputs.join("; ")
		),
	);

	// ---- Counts and inventory ---------------------------------------------

	let Recomputed_Counts = Recomputed
		.Certificate
		.get("Metadata")
		.and_then(|Each| Each.get("Counts"))
		.cloned()
		.unwrap_or(serde_json::Value::Null);

	let Cert_Counts = Cert
		.get("Metadata")
		.and_then(|Each| Each.get("Counts"))
		.cloned()
		.unwrap_or(serde_json::Value::Null);

	Report.Check(
		"Certificate.Counts equal the recomputed counts",
		Cert_Counts == Recomputed_Counts,
		&format!("certificate={} recomputed={Recomputed_Counts}", Cert_Counts),
	);

	let Summary = Recomputed
		.Plan
		.get("Summary")
		.cloned()
		.unwrap_or(serde_json::Value::Null);

	let Count = |Key:&str| -> u64 {
		Summary.get(Key).and_then(serde_json::Value::as_u64).unwrap_or(0)
	};

	Report.Info(
		"inventory",

		&format!(
			"{} profiles, {} variants, {} tier capabilities, {} routed prefixes, {} shared defines",

			Count("Profiles"),

			Count("Variants"),

			Count("Capabilities"),

			Count("RoutePrefixes"),

			Count("SharedDefines")
		),
	);

	Report
}
