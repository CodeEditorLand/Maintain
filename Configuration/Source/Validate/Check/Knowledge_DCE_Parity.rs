//! # Validate::Check::Knowledge_DCE_Parity: typed parity for the knowledge-DCE plan
//!
//! ## Contract
//!
//! - `Run(Options) -> Report`: the `knowledge-dce` validator is a thin adapter
//!   over the one `crate::KnowledgeDCE` machine; it owns no second decision
//!   validator, no second parser and no copied invariant list.
//! - `MUST` recompute the machine in memory (`KnowledgeDCE::Run::Fn(Root,
//!   Options{Write:false, Services:true})`) and report the single
//!   `KnowledgeDCE::Validate::Fn` invariant set.
//! - `MUST` cross-check the stored typed rows against that recomputation:
//!   `Derived::KnowledgeDCEPlan` / `Derived::KnowledgeDCEState` rows in
//!   `Target/Knowledge.redb`, the certificate `Land.Certificate/1` bytes, the
//!   digest chain (`Certificate.PlanDigest = sha256(recomputed plan text)`,
//!   `State.CertificateDigest = sha256(Certificate.json)`, stage keys),
//!   `Certificate.Inputs` direct SHA-256 values against the files on disk, and
//!   `Certificate.Counts`.
//! - `MUST NOT` write; the knowledge-DCE machine is the only writer and the
//!   store rows are its only plan/state artifact.
//! - The recomputed `RouteDispatch.ts` and `Certificate.Inputs` exact-freshness
//!   rows consume the derived SourceInventory file digest/byte-length facts when
//!   the snapshot is available and fall back to the canonical reads for missing
//!   or stale diagnostics.
//! - Skips cleanly (info) when both the certificate and the stored plan rows
//!   are absent.
//!
//! ## Limits
//!
//! - The recomputation reuses the stored state services cache when its
//!   content-addressed key matches; otherwise it runs the Rust service graph.
//! - Glob/directory digests in `Certificate.Inputs` are covered by comparing
//!   the whole `Certificate.json` with the recomputed certificate, not by
//!   re-walking the trees here.

use ::ValidateModel::{
	Options,
	Report,
	Repository::{Is_File, Read_Text, SHA256_File},
};

const Base_Relative: &str =
	Common::Profile::Layout::Build::GeneratedKnowledgeDCEDirectory::Const;

const Route_Dispatch_Relative: &str = "Element/Wind/Source/Service/TauriMainProcessService/Tier/Generated/RouteDispatch.ts";

/// The digest of a string value (the machine's canonical text digest).
fn Digest(Text: &str) -> String {
	::Generator::KnowledgeDCE::JSON::SHA256(Text)
}

/// Run the knowledge-DCE parity checks; returns a report.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("knowledge-dce");

	let Directory = Root.join(Base_Relative);

	let Certificate_Path = Directory.join("Certificate.json");

	// Read the plan and state kinds through one verified Store::Derived read
	// transaction.
	let Snapshot = match crate::KnowledgeDCE::Rows::Open_Snapshot(&Root) {
		Ok(Snapshot) => Snapshot,

		Err(Error) => {
			Report.Error("read Derived::KnowledgeDCEPlan rows", &Error);

			return Report;
		},
	};

	let Plan_Rows = match &Snapshot {
		Some(Snapshot) => {
			match crate::KnowledgeDCE::Rows::Read_Kind_From(
				Snapshot,
				Store::Derived::Kind::DerivedKindEnum::KnowledgeDCEPlan,
			) {
				Ok(Rows) => Rows,

				Err(Error) => {
					Report.Error("read Derived::KnowledgeDCEPlan rows", &Error);

					return Report;
				},
			}
		},

		None => None,
	};

	if !Is_File(&Certificate_Path) && Plan_Rows.is_none() {
		Report.Info(
			"knowledge-DCE artifacts",

			&format!(
				"{Base_Relative}/Certificate.json and Target/Knowledge.redb DerivedKnowledgeDCEPlan rows not present yet; skipped"
			),
		);

		return Report;
	}

	if !Is_File(&Certificate_Path) || Plan_Rows.is_none() {
		Report.Error(
			"knowledge-DCE artifacts complete",

			&format!(
				"{Base_Relative}/Certificate.json and Derived::KnowledgeDCEPlan rows must both exist"
			),
		);

		return Report;
	}

	let Plan_Rows = Plan_Rows.unwrap_or_default();

	let Cert_Text = match Read_Text(&Certificate_Path) {
		Ok(Text) => Text,

		Err(Error) => {
			Report.Error("read knowledge-dce/Certificate.json", &Error);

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

	let State_Rows = match &Snapshot {
		Some(Snapshot) => {
			match crate::KnowledgeDCE::Rows::Read_Kind_From(
				Snapshot,
				Store::Derived::Kind::DerivedKindEnum::KnowledgeDCEState,
			) {
				Ok(Some(Rows)) => Some(Rows),

				Ok(None) => {
					Report.Info(
						"Derived::KnowledgeDCEState rows",
						"not present; cache metadata check skipped",
					);

					None
				},

				Err(Error) => {
					Report
						.Error("read Derived::KnowledgeDCEState rows", &Error);

					None
				},
			}
		},

		None => {
			Report.Info(
				"Derived::KnowledgeDCEState rows",
				"not present; cache metadata check skipped",
			);

			None
		},
	};

	drop(Snapshot);

	let Plan = crate::KnowledgeDCE::Rows::Value_From_Rows(&Plan_Rows);

	let State = State_Rows
		.as_ref()
		.and_then(|Rows| crate::KnowledgeDCE::Rows::Value_From_Rows(Rows));

	// ---- One machine, one validator ---------------------------------------

	let Recomputed = match crate::KnowledgeDCE::Run::Fn(
		&Root,
		&crate::KnowledgeDCE::Run::Options { Write: false, Services: true },
	) {
		Ok(Outcome) => Outcome,

		Err(Error) => {
			Report.Error("knowledge-DCE recompute", &Error);

			return Report;
		},
	};

	let Failed: Vec<String> = Recomputed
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

	// The canonical certificate sorts invariants by ID (then Ok, Detail), while
	// the recomputation returns them in evaluation order; compare the same
	// canonical order.
	let mut Recomputed_Invariant_Rows = Recomputed.Invariants.clone();

	Recomputed_Invariant_Rows.sort_by(|A, B| {
		A.ID.cmp(&B.ID).then(A.Ok.cmp(&B.Ok)).then(A.Detail.cmp(&B.Detail))
	});

	let Recomputed_Invariants = serde_json::Value::Array(
		Recomputed_Invariant_Rows.iter().map(|Each| Each.JSON()).collect(),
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

	let Version =
		Hosted::JSON::Field::Str::Fn(&Recomputed.Certificate, "Version")
			.unwrap_or("")
			.to_string();

	let Plan_Version = Plan
		.as_ref()
		.and_then(|Each| Hosted::JSON::Field::Str::Fn(Each, "Version"))
		.unwrap_or("");

	let Cert_Version =
		Hosted::JSON::Field::Str::Fn(&Cert, "Version").unwrap_or("");

	Report.Check(
		"Plan.Version and Certificate.Version equal the machine version",
		Plan_Version == Version.as_str() && Cert_Version == Version.as_str(),
		&format!(
			"plan='{Plan_Version}' certificate='{Cert_Version}' machine='{Version}'"
		),
	);

	let Cert_Bytes_Digest = SHA256_File(&Certificate_Path).unwrap_or_default();

	let Plan_Digest = Cert
		.get("Metadata")
		.and_then(|Each| Hosted::JSON::Field::Str::Fn(Each, "PlanDigest"))
		.unwrap_or("")
		.to_string();

	let Plan_Stage_Digest = Cert
		.get("Stages")
		.and_then(serde_json::Value::as_array)
		.and_then(|Stages| {
			Stages.iter().find(|Each| {
				Hosted::JSON::Field::Str::Fn(Each, "Name").unwrap_or("")
					== "plan"
			})
		})
		.map(|Each| {
			Hosted::JSON::Field::Str::Fn(Each, "Digest")
				.unwrap_or("")
				.to_string()
		})
		.unwrap_or_default();

	let Recomputed_Plan_Digest = Digest(&Recomputed.Texts.Plan);

	Report.Check(
		"Certificate.PlanDigest equals sha256 of the recomputed plan text",
		Plan_Digest == Recomputed_Plan_Digest,
		&format!(
			"certificate={Plan_Digest} recomputed={Recomputed_Plan_Digest}"
		),
	);

	Report.Check(
		"Certificate.PlanDigest equals the plan stage digest",
		!Plan_Stage_Digest.is_empty() && Plan_Stage_Digest == Plan_Digest,
		&format!("planDigest={Plan_Digest} stage={Plan_Stage_Digest}"),
	);

	// ---- Typed artifact parity against the recomputation -------------------

	// The store returns rows sorted by key while the flatten order follows the
	// JSON object order (escaping can reorder siblings), so compare both sides
	// in the store's key order.
	let mut Plan_Rows = Plan_Rows;

	Plan_Rows.sort_by(|A, B| A.Key.cmp(&B.Key));

	let mut Expected_Plan_Rows = crate::KnowledgeDCE::Rows::Plan_Rows(
		&Recomputed.Plan,
		&Recomputed_Plan_Digest,
	);

	Expected_Plan_Rows.sort_by(|A, B| A.Key.cmp(&B.Key));

	Report.Check(
		"Derived::KnowledgeDCEPlan rows equal the recomputed plan",
		Plan_Rows == Expected_Plan_Rows,
		&format!(
			"stored={} rows recomputed={} rows",
			Plan_Rows.len(),
			Expected_Plan_Rows.len()
		),
	);

	let Recomputed_Cert_Digest = Digest(&Recomputed.Texts.Certificate);

	Report.Check(
		"Certificate.json equals the recomputed certificate",
		Cert_Text == Recomputed.Texts.Certificate,
		&format!(
			"on-disk={Cert_Bytes_Digest} recomputed={Recomputed_Cert_Digest}"
		),
	);

	if let Some(State_Rows) = &State_Rows {
		let mut Stored_State_Rows = State_Rows.clone();

		Stored_State_Rows.sort_by(|A, B| A.Key.cmp(&B.Key));

		let mut Expected_State_Rows = crate::KnowledgeDCE::Rows::State_Rows(
			&Recomputed.State,
			&Recomputed_Plan_Digest,
		);

		Expected_State_Rows.sort_by(|A, B| A.Key.cmp(&B.Key));

		let State = State.clone().unwrap_or(serde_json::Value::Null);

		let State_Problems = [
			(
				Hosted::JSON::Field::Str::Fn(&State, "PlanDigest")
					.unwrap_or("")
					!= Plan_Digest.as_str(),
				format!(
					"PlanDigest state={} certificate={Plan_Digest}",
					Hosted::JSON::Field::Str::Fn(&State, "PlanDigest")
						.unwrap_or("")
				),
			),
			(
				Hosted::JSON::Field::Str::Fn(&State, "CertificateDigest")
					.unwrap_or("")
					!= Cert_Bytes_Digest.as_str(),
				format!(
					"CertificateDigest state={} actual={Cert_Bytes_Digest}",
					Hosted::JSON::Field::Str::Fn(&State, "CertificateDigest")
						.unwrap_or("")
				),
			),
			(
				Hosted::JSON::Field::Str::Fn(&State, "Version").unwrap_or("")
					!= Cert_Version,
				format!(
					"Version state={} certificate={Cert_Version}",
					Hosted::JSON::Field::Str::Fn(&State, "Version")
						.unwrap_or("")
				),
			),
			(
				Stored_State_Rows != Expected_State_Rows,
				format!(
					"DerivedKnowledgeDCEState rows differ from the recomputed state (stored={} recomputed={})",
					State_Rows.len(),
					Expected_State_Rows.len()
				),
			),
		];

		let Problems: Vec<String> = State_Problems
			.into_iter()
			.filter(|(Bad, _)| *Bad)
			.map(|(_, Text)| Text)
			.collect();

		Report.Check(
			"DerivedKnowledgeDCEState rows agree with Certificate.json and the recomputed stages",

			Problems.is_empty(),

			&Problems.join("; "),
		);
	}

	let Snapshot = crate::Derivation::SourceInventory::Query::Snapshot(&Root).ok();

	let Route_Text = if Snapshot
		.as_ref()
		.and_then(|Snapshot| {
			crate::Derivation::SourceInventory::Query::File_Matches_Text(
				Snapshot,
				Route_Dispatch_Relative,
				Recomputed.Texts.RouteDispatch.as_str(),
			)
		}) == Some(true)
	{
		Some(Recomputed.Texts.RouteDispatch.clone())
	} else {
		Read_Text(&Root.join(Route_Dispatch_Relative)).ok()
	};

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

	let mut Stale_Inputs: Vec<String> = Vec::new();

	let mut Direct_Inputs = 0usize;

	let mut Glob_Inputs = 0usize;

	for Row in &Inputs {
		let Relative = Hosted::JSON::Field::Str::Fn(Row, "Path").unwrap_or("");

		if Hosted::JSON::Field::Str::Fn(Row, "Kind").unwrap_or("") == "Glob"
			|| Relative.contains('*')
		{
			Glob_Inputs += 1;

			continue;
		}

		Direct_Inputs += 1;

		let Expected = Hosted::JSON::Field::Str::Fn(Row, "SHA256")
			.unwrap_or("")
			.to_lowercase();

		let Fresh_From_Facts = match Snapshot.as_ref().and_then(|Snapshot| {
			crate::Derivation::SourceInventory::Query::File_Digest(Snapshot, Relative)
		}) {
			Some((Digest, _)) => Digest == Expected.as_str(),

			None => false,
		};

		if Fresh_From_Facts {
			continue;
		}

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

	let Count = |Key: &str| -> u64 {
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
