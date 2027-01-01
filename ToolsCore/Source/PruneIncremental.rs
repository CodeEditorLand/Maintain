//! # ToolsCore::PruneIncremental: the one owner of target cache cleanup
//!
//! ## Contract
//!
//! - Dry run by default: reports stale entries and removes nothing.
//! - `Incremental` (the `Maintain Clean` default) deletes every session beyond
//!   the newest `--Keep` (default 1, clamped to at least 1) per crate per
//!   target profile under `<TargetDir>/<profile>/incremental`. There is no
//!   per-invocation deletion cap; the display list is capped, the deletion set
//!   is not.
//! - `Temp` deletes entries directly under `<TargetDir>/tmp` (Cargo's shared
//!   temporary directory); the `tmp` directory itself is left in place.
//! - `Cache` deletes `<TargetDir>/build-reactor`, the rebuildable Land cache
//!   (frontend, bundle and registry caches). Build artifacts under
//!   `<TargetDir>/<profile>/build`, `.turbo`, packages and sources are never
//!   touched.
//! - `All` runs the three scopes above. `--Profile` restricts incremental
//!   scanning to one target profile and is refused for `Temp`, `Cache` and
//!   `All`.
//! - `--Budget <bytes>` treats the whole `<TargetDir>` footprint as a ceiling:
//!   only the largest eligible candidates needed to bring the projected
//!   footprint to the budget are selected. Keep rules still win; a budget that
//!   cannot be met without deleting a kept session reports `budgetMet:false`.
//! - `--Apply` performs the planned removals; `--Force` bypasses the active
//!   build guard; `--JSON` prints one machine-readable report
//!   (`land.maintain-clean/v1`).
//! - Refuses while cargo/rustc/Maintain/Rest processes are running (exit 2)
//!   unless `--Force` is passed. The current process is excluded from the probe
//!   so `Maintain Clean` does not refuse on itself.
//! - Deletion is two-phase and safe: the candidate path is re-validated, the
//!   parent must be the expected `incremental/`, `tmp/` or Target directory,
//!   symlinks/reparse points are skipped, the entry is atomically renamed into
//!   `<TargetDir>/.land-clean-trash/run-<pid>-<nanos>/`, then removed there. A
//!   failed rename leaves the original untouched; a failed trash cleanup is
//!   reported and retried by the next `--Apply`.
//! - Active-process detection is re-run immediately before the first rename
//!   when `--Apply` is used without `--Force`.
//!
//! ## Limits
//!
//! - Process detection uses `tasklist` on Windows and `ps` elsewhere; an
//!   unavailable process lister is treated as no active build (same as the
//!   previous pruner). A process that starts after the pre-delete re-check can
//!   still race a deletion; run only while no build is active.
//! - Only `cargo`, `rustc`, `Maintain` and `Rest` are watched; linker, Tauri,
//!   Node or package-manager helper processes are not probed.
//! - `--TargetDir` resolves relative to the Land root, defaulting to `Target`.
//! - `Session` is internal incremental-scan state for one discovered session
//!   directory (full path, name, mtime, mode); not a domain row or Container
//!   body. The typed rows are `Options`, `Candidate`, `SectionReport` and
//!   `Report`.
//! - `--Keep` is per crate, per profile, and the newest session per crate is
//!   always kept even when `--Keep 0` is passed.
//! - `--Budget` measures the whole target directory even when `--Profile`
//!   restricts incremental candidates; budget can therefore remain unmet when
//!   other profiles or build artifacts dominate.
//! - `LAND_BUILD_GC` opt-in hook around `Maintain Build`: unset/`off`/`0` means
//!   no automatic cleanup; `dry-run`/`dryrun`/`report` reports before and
//!   after; `1`/`on`/`true`/`yes`/`apply`/`both` runs incremental GC with
//!   `--Apply --Keep ${LAND_BUILD_GC_KEEP:-1}` before and after a real profile
//!   build. Unknown values stay off. Hook failures are reported and never fail
//!   the build.
//!
//! Because: Cargo never garbage-collects sessions of other feature/metadata
//! hashes, and one `LibraryMountain-*` session can be several GiB. The only
//! CLI surface is `Maintain Clean`, which runs `Execute` over this engine.

use std::{
	path::{Path, PathBuf},
	process::Command,
	time::UNIX_EPOCH,
};

/// Schema tag printed by `Maintain Clean --JSON`.
pub const Schema_Tag: &str = "land.maintain-clean/v1";

/// Session directory pattern: `<crate>-<hash>-<mode>`.
pub const Session_Pattern: &str = r"^(.*)-([0-9a-z]{8,})-([a-z0-9_]+)$";

/// Trash directory under the target directory used by two-phase deletion.
pub const Trash_Directory: &str = ".land-clean-trash";

/// Human-output display cap only; deletion and JSON never use this cap.
const Display_Limit: usize = 20;

/// The cleanup scope selected by `Maintain Clean [Operation]`.
#[derive(
	clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq, serde::Serialize,
)]
pub enum Scope {
	/// Reclaim stale Cargo incremental sessions beyond `--Keep` per crate.
	#[value(name = "Incremental")]
	Incremental,

	/// Reclaim entries under `<TargetDir>/tmp`.
	#[value(name = "Temp")]
	Temp,

	/// Reclaim `<TargetDir>/build-reactor` rebuildable caches.
	#[value(name = "Cache")]
	Cache,

	/// Reclaim incremental sessions, target temp entries and rebuildable
	/// caches.
	#[value(name = "All")]
	All,
}

impl Scope {
	/// The canonical operation name used in reports and messages.
	pub fn Label(self) -> &'static str {
		match self {
			Scope::Incremental => "Incremental",

			Scope::Temp => "Temp",

			Scope::Cache => "Cache",

			Scope::All => "All",
		}
	}

	fn Includes_Incremental(self) -> bool {
		matches!(self, Scope::Incremental | Scope::All)
	}

	fn Includes_Temp(self) -> bool { matches!(self, Scope::Temp | Scope::All) }

	fn Includes_Cache(self) -> bool {
		matches!(self, Scope::Cache | Scope::All)
	}
}

/// One `Maintain Clean` request.
#[derive(Debug, Clone)]
pub struct Options {
	pub Scope: Scope,

	pub Apply: bool,

	pub Force: bool,

	pub Keep: usize,

	pub TargetDir: Option<PathBuf>,

	pub Profile: Option<String>,

	pub Budget: Option<u64>,

	pub JSON: bool,
}

impl Default for Options {
	fn default() -> Self {
		Self {
			Scope: Scope::Incremental,

			Apply: false,

			Force: false,

			Keep: 1,

			TargetDir: None,

			Profile: None,

			Budget: None,

			JSON: false,
		}
	}
}

/// One cleanup candidate; `Full` and `Parent` are internal path guards and are
/// not serialized.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
	pub Kind: String,

	pub Profile: Option<String>,

	pub Crate: Option<String>,

	pub Mode: Option<String>,

	pub Name: String,

	pub Bytes: u64,

	pub MtimeMs: u64,

	pub Path: String,

	pub Selected: bool,

	pub Removed: bool,

	#[serde(skip)]
	pub Parent: PathBuf,

	#[serde(skip)]
	pub Full: PathBuf,

	#[serde(skip)]
	pub IsDirectory: bool,
}

/// One scanned scope (one target profile's `incremental`, `tmp` or
/// `build-reactor`).
#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionReport {
	pub Kind: String,

	pub Profile: Option<String>,

	pub Path: String,

	pub CandidateCount: usize,

	pub CandidateBytes: u64,

	pub SelectedCount: usize,

	pub SelectedBytes: u64,

	pub Removed: usize,

	pub RemovedBytes: u64,

	pub Candidates: Vec<Candidate>,
}

/// The complete result of one `Maintain Clean` run; serialized verbatim by
/// `--JSON`.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
	pub Schema: &'static str,

	pub Operation: String,

	pub Mode: String,

	pub TargetDir: String,

	pub Profile: Option<String>,

	pub Keep: usize,

	pub Force: bool,

	pub Refused: bool,

	pub ExitCode: i32,

	pub Message: String,

	pub TotalBytes: Option<u64>,

	pub BudgetBytes: Option<u64>,

	pub ProjectedBytes: Option<u64>,

	pub BudgetMet: Option<bool>,

	pub CandidateCount: usize,

	pub CandidateBytes: u64,

	pub SelectedCount: usize,

	pub SelectedBytes: u64,

	pub Removed: usize,

	pub RemovedBytes: u64,

	pub Failed: usize,

	pub Errors: Vec<String>,

	pub ActiveProcesses: Vec<String>,

	pub Sections: Vec<SectionReport>,
}

/// Validates one cleanup request: Keep keeps at least one incremental session
/// and Budget is non-zero.
pub fn Validate_Options(Body: &Options) -> Result<(), String> {
	if Body.Keep == 0 {
		return Err(String::from(
			"prune options: Keep must keep at least one session",
		));
	}

	if Body.Budget == Some(0) {
		return Err(String::from(
			"prune options: Budget must be non-zero when set",
		));
	}

	Ok(())
}

/// Validates one cleanup candidate: Kind, Name and Path are required and a
/// removed candidate was selected.
pub fn Validate_Candidate(Body: &Candidate) -> Result<(), String> {
	if Body.Kind.trim().is_empty()
		|| Body.Name.trim().is_empty()
		|| Body.Path.trim().is_empty()
	{
		return Err(format!(
			"prune candidate `{}`: Kind, Name and Path are required",
			Body.Name
		));
	}

	if Body.Removed && !Body.Selected {
		return Err(format!(
			"prune candidate `{}`: Removed requires Selected",
			Body.Name
		));
	}

	Ok(())
}

/// Validates one section report: Kind and Path are required and
/// selected/removed counts never exceed candidates.
pub fn Validate_Section_Report(Body: &SectionReport) -> Result<(), String> {
	if Body.Kind.trim().is_empty() || Body.Path.trim().is_empty() {
		return Err(String::from("prune section: Kind and Path are required"));
	}

	if Body.SelectedCount > Body.CandidateCount
		|| Body.Removed > Body.SelectedCount
		|| Body.SelectedBytes > Body.CandidateBytes
		|| Body.RemovedBytes > Body.SelectedBytes
	{
		return Err(format!(
			"prune section `{}`: counts must satisfy removed <= selected <= candidates",
			Body.Kind
		));
	}

	for Candidate in &Body.Candidates {
		Validate_Candidate(Candidate)?;
	}

	Ok(())
}

/// Validates one cleanup report: schema, operation and the
/// candidate/selected/removed ordering invariants.
pub fn Validate_Report(Body: &Report) -> Result<(), String> {
	if Body.Schema.trim().is_empty() || Body.Operation.trim().is_empty() {
		return Err(String::from(
			"prune report: Schema and Operation are required",
		));
	}

	if Body.SelectedCount > Body.CandidateCount
		|| Body.Removed > Body.SelectedCount
		|| Body.SelectedBytes > Body.CandidateBytes
		|| Body.RemovedBytes > Body.SelectedBytes
	{
		return Err(String::from(
			"prune report: counts must satisfy removed <= selected <= candidates",
		));
	}

	for Section in &Body.Sections {
		Validate_Section_Report(Section)?;
	}

	Ok(())
}

// Canonical prune-request Container kind (`Body = Options`).
Common::Define_Notice_Kind!(
	OptionsKind,
	"PruneOptions",
	Options,
	Columns = [
		"Scope",
		"Apply",
		"Force",
		"Keep",
		"TargetDir",
		"Profile",
		"Budget",
		"JSON"
	],

	Validate = Validate_Options
);

/// Canonical Container row for one cleanup request.
pub type OptionsContainer = Common::Notice::Row<OptionsKind>;

// Canonical prune-candidate Container kind (`Body = Candidate`).
Common::Define_Notice_Kind!(
	CandidateKind,

	"PruneCandidate",

	Candidate,

	Columns = [
		"Kind",

		"Profile",

		"Crate",

		"Mode",

		"Name",

		"Bytes",

		"MtimeMs",

		"Path",

		"Selected",

		"Removed",

		"Parent",

		"Full",

		"IsDirectory"
	],

	Validate = Validate_Candidate
);

/// Canonical Container row for one cleanup candidate.
pub type CandidateContainer = Common::Notice::Row<CandidateKind>;

// Canonical prune-section Container kind (`Body = SectionReport`).
Common::Define_Notice_Kind!(
	SectionReportKind,

	"PruneSectionReport",

	SectionReport,

	Columns = [
		"Kind",

		"Profile",

		"Path",

		"CandidateCount",

		"CandidateBytes",

		"SelectedCount",

		"SelectedBytes",

		"Removed",

		"RemovedBytes",

		"Candidates"
	],

	Validate = Validate_Section_Report
);

/// Canonical Container row for one scanned cleanup scope.
pub type SectionReportContainer = Common::Notice::Row<SectionReportKind>;

// Canonical prune-report Container kind (`Body = Report`).
Common::Define_Notice_Kind!(
	ReportKind,

	"PruneReport",

	Report,

	Columns = [
		"Schema",

		"Operation",

		"Mode",

		"TargetDir",

		"Profile",

		"Keep",

		"Force",

		"Refused",

		"ExitCode",

		"Message",

		"TotalBytes",

		"BudgetBytes",

		"ProjectedBytes",

		"BudgetMet",

		"CandidateCount",

		"CandidateBytes",

		"SelectedCount",

		"SelectedBytes",

		"Removed",

		"RemovedBytes",

		"Failed",

		"Errors",

		"ActiveProcesses",

		"Sections"
	],

	Validate = Validate_Report
);

/// Canonical Container row for one complete cleanup report.
pub type ReportContainer = Common::Notice::Row<ReportKind>;

impl Options {

	/// Wraps this cleanup request as one canonical Container row.
	pub fn As_Container(&self) -> OptionsContainer {
		OptionsContainer::From_Body(
			format!("PruneOptions:{}", self.Scope.Label()),

			self.clone(),
		)
	}
}

impl Candidate {

	/// Wraps this cleanup candidate as one canonical Container row.
	pub fn As_Container(&self) -> CandidateContainer {
		CandidateContainer::From_Body(
			format!("PruneCandidate:{}:{}", self.Kind, self.Name),

			self.clone(),
		)
	}
}

impl SectionReport {

	/// Wraps this section report as one canonical Container row.
	pub fn As_Container(&self) -> SectionReportContainer {
		SectionReportContainer::From_Body(
			format!("PruneSection:{}:{}", self.Kind, self.Path),

			self.clone(),
		)
	}
}

impl Report {

	/// Wraps this cleanup report as one canonical Container row.
	pub fn As_Container(&self) -> ReportContainer {
		ReportContainer::From_Body(String::from("PruneReport"), self.clone())
	}
}

/// Parse a `--Budget` value: bytes (`1048576`) or a binary suffix
/// (`KiB`, `MiB`, `GiB`, `TiB`, `K`, `M`, `G`, `T`, `KB`, `MB`, `GB`, `TB`,
/// `B`; case-insensitive, decimals allowed with a suffix).
///
/// # Errors
///
/// Returns a message for an empty, negative, non-numeric or overflowing value.
pub fn Parse_Bytes(Text: &str) -> Result<u64, String> {

	let Trimmed = Text.trim();

	if Trimmed.is_empty() {
		return Err("budget must not be empty".to_string());
	}

	let Lower = Trimmed.to_ascii_lowercase();

	let (Number, Multiplier) = if let Some(Value) = Lower.strip_suffix("tib") {
		(Value, 1024u64.pow(4))
	} else if let Some(Value) = Lower.strip_suffix("gib") {
		(Value, 1024u64.pow(3))
	} else if let Some(Value) = Lower.strip_suffix("mib") {
		(Value, 1024u64.pow(2))
	} else if let Some(Value) = Lower.strip_suffix("kib") {
		(Value, 1024u64)
	} else if let Some(Value) = Lower.strip_suffix("tb") {
		(Value, 1024u64.pow(4))
	} else if let Some(Value) = Lower.strip_suffix("gb") {
		(Value, 1024u64.pow(3))
	} else if let Some(Value) = Lower.strip_suffix("mb") {
		(Value, 1024u64.pow(2))
	} else if let Some(Value) = Lower.strip_suffix("kb") {
		(Value, 1024u64)
	} else if let Some(Value) = Lower.strip_suffix('t') {
		(Value, 1024u64.pow(4))
	} else if let Some(Value) = Lower.strip_suffix('g') {
		(Value, 1024u64.pow(3))
	} else if let Some(Value) = Lower.strip_suffix('m') {
		(Value, 1024u64.pow(2))
	} else if let Some(Value) = Lower.strip_suffix('k') {
		(Value, 1024u64)
	} else if let Some(Value) = Lower.strip_suffix('b') {
		(Value, 1)
	} else {
		(Lower.as_str(), 1)
	};

	let Number = Number.trim();

	if Number.is_empty() {
		return Err(format!(
			"invalid budget '{Text}': missing number before suffix"
		));
	}

	if let Ok(Exact) = Number.parse::<u64>() {
		return Exact.checked_mul(Multiplier).ok_or_else(|| {
			format!("invalid budget '{Text}': value overflows u64 bytes")
		});
	}

	let Value: f64 = Number.parse().map_err(|_| {
		format!(
			"invalid budget '{Text}': use bytes or a suffix such as MiB/GiB"
		)
	})?;

	if !Value.is_finite() || Value < 0.0 {
		return Err(format!(
			"invalid budget '{Text}': value must be finite and non-negative"
		));
	}

	let Bytes = Value * (Multiplier as f64);

	if !Bytes.is_finite() || Bytes > (u64::MAX as f64) {
		return Err(format!(
			"invalid budget '{Text}': value overflows u64 bytes"
		));
	}

	Ok(Bytes.round() as u64)
}

/// Run `Maintain Clean` against the real process probe.
pub fn Run_Report(Root: &Path, Options: &Options) -> Report {

	Run_With_Probe(Root, Options, &|| ActiveProcesses())
}

/// Run `Maintain Clean` with an injected active-process probe (used by tests to
/// pin the guard and the pre-delete re-check deterministically).
pub(crate) fn Run_With_Probe(
	Root: &Path,

	Options: &Options,

	Probe: &dyn Fn() -> Vec<String>,
) -> Report {

	let Keep = Options.Keep.max(1);

	let TargetDir = Resolve_Target(Root, &Options.TargetDir);

	let mut Out = Base_Report(Options, &TargetDir, Keep);

	if Options.Profile.is_some() && Options.Scope != Scope::Incremental {
		Out.ExitCode = 1;

		Out.Message = format!(
			"--Profile applies only to Incremental cleanup; scope {} does not accept it",

			Options.Scope.Label()
		);

		return Out;
	}

	if let Some(Profile) = &Options.Profile {
		if let Err(Cause) = Validate_Profile(Profile) {
			Out.ExitCode = 1;

			Out.Message = Cause;

			return Out;
		}
	}

	if !TargetDir.is_dir() {
		Out.ExitCode = 1;

		Out.Message =
			format!("Target directory not found: {}", TargetDir.display());

		return Out;
	}

	let Active = Probe();

	if !Active.is_empty() && !Options.Force {
		Out.Refused = true;

		Out.ExitCode = 2;

		Out.ActiveProcesses = Sorted_Unique(&Active);

		Out.Message = Refusal_Message(&Out.ActiveProcesses);

		return Out;
	}

	if Options.Budget.is_some() {
		let Total = DirBytes(&TargetDir);

		Out.TotalBytes = Some(Total);

		Out.BudgetBytes = Options.Budget;

		Out.ProjectedBytes = Some(Total);

		Out.BudgetMet = Options.Budget.map(|Budget| Total <= Budget);
	}

	let Pattern = Hosted::Regex::Compile::Fn(Session_Pattern)
		.expect("session pattern regex is valid");

	let mut Sections: Vec<SectionReport> = Vec::new();

	if Options.Scope.Includes_Incremental() {
		Sections.extend(Scan_Incremental(
			&TargetDir,

			Options.Profile.as_deref(),

			Keep,

			&Pattern,
		));
	}

	if Options.Scope.Includes_Temp() {
		if let Some(Section) = Scan_Temp(&TargetDir) {
			Sections.push(Section);
		}
	}

	if Options.Scope.Includes_Cache() {
		if let Some(Section) = Scan_Cache(&TargetDir) {
			Sections.push(Section);
		}
	}

	if let Some((Projected, Met)) =
		Select_Candidates(&mut Sections, Options.Budget, Out.TotalBytes)

	{
		Out.ProjectedBytes = Some(Projected);

		Out.BudgetMet = Some(Met);
	}

	Out.CandidateCount = Sections.iter().map(|Each| Each.CandidateCount).sum();

	Out.CandidateBytes = Sections.iter().map(|Each| Each.CandidateBytes).sum();

	Out.SelectedCount = Sections.iter().map(|Each| Each.SelectedCount).sum();

	Out.SelectedBytes = Sections.iter().map(|Each| Each.SelectedBytes).sum();

	if Out.CandidateCount == 0 {
		Out.Sections = Sections;

		Out.Message = Empty_Message(Options, &TargetDir, Keep, Out.BudgetMet);

		return Out;
	}

	if Options.Apply && Out.SelectedCount > 0 {
		if !Options.Force {
			let ActiveNow = Probe();

			if !ActiveNow.is_empty() {
				Out.Refused = true;

				Out.ExitCode = 2;

				Out.ActiveProcesses = Sorted_Unique(&ActiveNow);

				Out.Message = Refusal_Message(&Out.ActiveProcesses);

				Out.Sections = Sections;

				return Out;
			}
		}

		let TrashRoot = TargetDir.join(Trash_Directory);

		// Retry cleanup of any tombstone a previous --Apply could not finish.
		if TrashRoot.exists() {
			let _ = Remove_Path(&TrashRoot);
		}

		let RunDir = TrashRoot.join(format!(
			"run-{}-{}",

			std::process::id(),

			Hosted::Time::Now_Nanos::Fn()
		));

		if let Err(Cause) = std::fs::create_dir_all(&RunDir) {
			Out.Failed = Out.SelectedCount;

			Out.Errors.push(format!(
				"cannot create trash directory {}: {Cause}",

				RunDir.display()
			));

			Out.ExitCode = 1;

			Out.Message = format!("failed to prepare safe deletion: {Cause}");

			Out.Sections = Sections;

			return Out;
		}

		let mut Order: Vec<(usize, usize)> = Vec::new();

		for (SIndex, Section) in Sections.iter().enumerate() {
			for (CIndex, Item) in Section.Candidates.iter().enumerate() {
				if Item.Selected {
					Order.push((SIndex, CIndex));
				}
			}
		}

		Order.sort_by(|&(LeftS, LeftC), &(RightS, RightC)| {
			let Left = &Sections[LeftS].Candidates[LeftC];

			let Right = &Sections[RightS].Candidates[RightC];

			Right
				.Bytes
				.cmp(&Left.Bytes)
				.then_with(|| LeftS.cmp(&RightS))
				.then_with(|| Left.Name.cmp(&Right.Name))
		});

		let mut Seq: u64 = 0;

		for (SIndex, CIndex) in Order {
			Seq += 1;

			let Outcome = {
				Remove_Candidate(
					&TargetDir,

					&Sections[SIndex].Candidates[CIndex],

					&RunDir,

					Seq,
				)
			};

			match Outcome {
				Ok(()) => {
					let Bytes = Sections[SIndex].Candidates[CIndex].Bytes;

					Sections[SIndex].Candidates[CIndex].Removed = true;

					Sections[SIndex].Removed += 1;

					Sections[SIndex].RemovedBytes += Bytes;

					Out.Removed += 1;

					Out.RemovedBytes += Bytes;
				},

				Err(Cause) => {
					Out.Failed += 1;

					Out.Errors.push(Cause);
				},
			}
		}

		// Best-effort cleanup: non-empty trash (locked leftovers) stays for the
		// next --Apply to retry.
		let _ = std::fs::remove_dir(&RunDir);

		let _ = std::fs::remove_dir(&TrashRoot);

		if Out.Failed > 0 {
			Out.ExitCode = 1;
		}
	}

	Out.Sections = Sections;

	Out.Message = Summarize(&Out, Options);

	Out
}

/// Print the report (human text or `--JSON`) and return the process exit code.
pub fn Execute(Root: &Path, Options: &Options) -> i32 {

	let Report = Run_Report(Root, Options);

	if Options.JSON {
		match Render_JSON(&Report) {
			Ok(Text) => println!("{Text}"),

			Err(Cause) => {
				eprintln!("error: cannot encode clean report: {Cause}");

				return 1;
			},
		}
	} else {
		Print_Report(&Report, Options);
	}

	Report.ExitCode
}

/// Serialize one report as deterministic pretty JSON with a trailing newline
/// (the `println!` in `Execute` adds the newline).
pub fn Render_JSON(Report: &Report) -> Result<String, serde_json::Error> {

	serde_json::to_string_pretty(Report)
}

/// Whether the opt-in `Maintain Build` GC hook is active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Build_Gc_Mode {

	Off,

	DryRun,

	Apply,
}

/// Parse `LAND_BUILD_GC`; unknown values stay off (the safe default).
pub fn Build_Gc_Mode_From_Value(Value: Option<&str>) -> Build_Gc_Mode {

	match Value.map(|Each| Each.trim().to_ascii_lowercase()).as_deref() {
		None | Some("") | Some("0") | Some("off") | Some("false")

		| Some("no") => Build_Gc_Mode::Off,

		Some("dry-run") | Some("dryrun") | Some("report") => {
			Build_Gc_Mode::DryRun
		},

		Some("1") | Some("on") | Some("true") | Some("yes") | Some("apply")

		| Some("both") => Build_Gc_Mode::Apply,

		Some(_) => Build_Gc_Mode::Off,
	}
}

/// The effective `LAND_BUILD_GC` mode; unset means `Off`.
pub fn Build_Gc_Mode() -> Build_Gc_Mode {

	Build_Gc_Mode_From_Value(
		Hosted::Environment::Read::String("LAND_BUILD_GC").as_deref(),
	)
}

/// Best-effort pre/post incremental GC hook for `Maintain Build`, enabled only
/// by `LAND_BUILD_GC`. Failures and active-build refusals are printed and
/// never fail the build.
pub fn Run_Build_Gc(Root: &Path, Phase: &str) {

	let Mode = Build_Gc_Mode();

	if Mode == Build_Gc_Mode::Off {
		return;
	}

	let Apply = Mode == Build_Gc_Mode::Apply;

	let Keep = Hosted::Environment::Read::String("LAND_BUILD_GC_KEEP")
		.and_then(|Each| Each.trim().parse::<usize>().ok())
		.filter(|Each| *Each >= 1)
		.unwrap_or(1);

	println!(
		"\n[build-gc:{Phase}] Maintain Clean Incremental {} (LAND_BUILD_GC)",

		if Apply { "PRUNE" } else { "DRY-RUN" }
	);

	let Options = Options {
		Scope: Scope::Incremental,

		Apply,

		Force: false,

		Keep,

		TargetDir: None,

		Profile: None,

		Budget: None,

		JSON: false,
	};

	let Code = Execute(Root, &Options);

	if Code != 0 {
		eprintln!(
			"[build-gc:{Phase}] Maintain Clean exited {Code}; continuing without deleting."
		);
	}
}

/// Build the base report before scanning.
fn Base_Report(Options: &Options, TargetDir: &Path, Keep: usize) -> Report {

	Report {
		Schema: Schema_Tag,

		Operation: Options.Scope.Label().to_string(),

		Mode: match Options.Apply {
			true => "Apply".to_string(),

			false => "DryRun".to_string(),
		},

		TargetDir: TargetDir.to_string_lossy().to_string(),

		Profile: Options.Profile.clone(),

		Keep,

		Force: Options.Force,

		Refused: false,

		ExitCode: 0,

		Message: String::new(),

		TotalBytes: None,

		BudgetBytes: Options.Budget,

		ProjectedBytes: None,

		BudgetMet: None,

		CandidateCount: 0,

		CandidateBytes: 0,

		SelectedCount: 0,

		SelectedBytes: 0,

		Removed: 0,

		RemovedBytes: 0,

		Failed: 0,

		Errors: Vec::new(),

		ActiveProcesses: Vec::new(),

		Sections: Vec::new(),
	}
}

/// Resolve `--TargetDir` relative to the Land root.
fn Resolve_Target(Root: &Path, TargetDir: &Option<PathBuf>) -> PathBuf {

	match TargetDir {
		Some(Path) => {
			if Path.is_absolute() {
				Path.clone()
			} else {
				Root.join(Path)
			}
		},

		None => {
			Root.join(Common::Profile::Layout::Build::TargetDirectory::Const)
		},
	}
}

/// A profile filter must be one plain directory name directly under the target
/// directory.
fn Validate_Profile(Profile: &str) -> Result<(), String> {

	if Profile.is_empty() || Profile == "." || Profile == ".." {
		return Err(format!(
			"invalid --Profile '{Profile}': expected one target profile directory name"
		));
	}

	if Profile == Trash_Directory {
		return Err(format!(
			"invalid --Profile '{Profile}': reserved cleanup directory"
		));
	}

	if Profile.chars().any(|Each| {
		Each == '/' || Each == '\\' || Each == ':' || Each.is_control()
	}) {
		return Err(format!(
			"invalid --Profile '{Profile}': must not contain path separators or control characters"
		));
	}

	Ok(())
}

/// Refusal message shared by the initial guard and the pre-delete re-check.
fn Refusal_Message(Active: &[String]) -> String {

	format!(
		"Refusing to clean while build processes are running ({}). Wait for the build to finish, or pass --Force if you are sure.",

		Active.join(", ")
	)
}

/// Sorted, de-duplicated process list for stable messages and JSON.
fn Sorted_Unique(Items: &[String]) -> Vec<String> {

	let mut Unique = Items.to_vec();

	Unique.sort();

	Unique.dedup();

	Unique
}

/// No-candidate message for the selected scope.
fn Empty_Message(
	Options: &Options,

	TargetDir: &Path,

	Keep: usize,

	BudgetMet: Option<bool>,
) -> String {

	let mut Message = match Options.Scope {
		Scope::Incremental => {
			format!(
				"No stale incremental sessions under {} (keep newest {Keep} per crate)",

				TargetDir.display()
			)
		},

		Scope::Temp => {
			format!(
				"No target temp entries under {}",

				TargetDir.join("tmp").display()
			)
		},

		Scope::Cache => {
			format!(
				"No rebuildable cache under {}",

				TargetDir.join("build-reactor").display()
			)
		},

		Scope::All => {
			format!(
				"No stale incremental sessions, temp entries or rebuildable caches under {}",

				TargetDir.display()
			)
		},
	};

	if BudgetMet == Some(false) {
		Message.push_str("; budget not met");

		if let Some(Budget) = Options.Budget {
			let _ = write!(Message, " (budget {:.1} MiB)", MiB(Budget));
		}
	}

	Message
}

/// Select candidates under `--Keep`/budget rules and fill section counts.
/// Returns `Some((projected_bytes, budget_met))` when a budget is set.
fn Select_Candidates(
	Sections: &mut [SectionReport],

	Budget: Option<u64>,

	TotalBytes: Option<u64>,
) -> Option<(u64, bool)> {

	let mut All: Vec<(usize, usize, u64)> = Vec::new();

	for (SIndex, Section) in Sections.iter().enumerate() {
		for (CIndex, Item) in Section.Candidates.iter().enumerate() {
			All.push((SIndex, CIndex, Item.Bytes));
		}
	}

	let mut Chosen = vec![false; All.len()];

	let Budget_Outcome = match Budget {
		None => {
			for Flag in Chosen.iter_mut() {
				*Flag = true;
			}

			None
		},

		Some(Budget) => {
			let mut Remaining = TotalBytes.unwrap_or(0);

			let mut Order: Vec<usize> = (0..All.len()).collect();

			Order.sort_by(|&Left, &Right| {
				let LeftBytes = All[Left].2;

				let RightBytes = All[Right].2;

				RightBytes
					.cmp(&LeftBytes)
					.then_with(|| All[Left].0.cmp(&All[Right].0))
					.then_with(|| {
						Sections[All[Left].0].Candidates[All[Left].1].Name.cmp(
							&Sections[All[Right].0].Candidates[All[Right].1]
								.Name,
						)
					})
			});

			for Index in Order {
				if Remaining <= Budget {
					break;
				}

				Chosen[Index] = true;

				Remaining = Remaining.saturating_sub(All[Index].2);
			}

			Some((Remaining, Remaining <= Budget))
		},
	};

	for (Index, (SIndex, CIndex, _)) in All.iter().enumerate() {
		Sections[*SIndex].Candidates[*CIndex].Selected = Chosen[Index];
	}

	for Section in Sections.iter_mut() {
		Section.CandidateCount = Section.Candidates.len();

		Section.CandidateBytes =
			Section.Candidates.iter().map(|Each| Each.Bytes).sum();

		Section.SelectedCount =
			Section.Candidates.iter().filter(|Each| Each.Selected).count();

		Section.SelectedBytes = Section
			.Candidates
			.iter()
			.filter(|Each| Each.Selected)
			.map(|Each| Each.Bytes)
			.sum();
	}

	Budget_Outcome
}

/// Scan `<TargetDir>/<profile>/incremental` and return one section per profile
/// with candidates beyond the newest `Keep` sessions per crate.
fn Scan_Incremental(
	TargetDir: &Path,

	Profile: Option<&str>,

	Keep: usize,

	Pattern: &regex::Regex,
) -> Vec<SectionReport> {

	let mut Profiles: Vec<String> = Vec::new();

	match Profile {
		Some(Name) => {
			let ProfileDir = TargetDir.join(Name);

			if Is_Real_Dir(&ProfileDir)

				&& Is_Real_Dir(&ProfileDir.join("incremental"))

			{
				Profiles.push(Name.to_string());
			}
		},

		None => {
			if let Ok(Entries) = std::fs::read_dir(TargetDir) {
				for Entry in Entries.filter_map(Result::ok) {
					let Ok(FileType) = Entry.file_type() else {
						continue;
					};

					if FileType.is_symlink() || !FileType.is_dir() {
						continue;
					}

					let Name = Entry.file_name().to_string_lossy().to_string();

					if Name == Trash_Directory {
						continue;
					}

					if Is_Real_Dir(&Entry.path().join("incremental")) {
						Profiles.push(Name);
					}
				}
			}
		},
	}

	Profiles.sort();

	let mut Sections: Vec<SectionReport> = Vec::new();

	for ProfileName in Profiles {
		let Incremental = TargetDir.join(&ProfileName).join("incremental");

		let Ok(Entries) = std::fs::read_dir(&Incremental) else {
			continue;
		};

		let mut Groups: BBTreeMap<String, Vec<Session>> = BBTreeMap::new();

		for Entry in Entries.filter_map(Result::ok) {
			let Ok(FileType) = Entry.file_type() else {
				continue;
			};

			if FileType.is_symlink() || !FileType.is_dir() {
				continue;
			}

			let Full = Entry.path();

			let Name = Entry.file_name().to_string_lossy().to_string();

			let (Crate, ModeName) = match Pattern.captures(&Name) {
				Some(Capture) => {
					(Capture[1].to_string(), Capture[3].to_string())
				},

				None => (Name.clone(), "?".to_string()),
			};

			let Mtime = Mtime_Ms(&Full);

			Groups.entry(Crate).or_default().push(Session {
				Full,

				Name,

				Mtime,

				ModeName,
			});
		}

		let mut Stale: Vec<(String, Session)> = Vec::new();

		for (Crate, mut Sessions) in Groups {
			// Newest first; name ascending breaks equal-mtime ties
			// deterministically (matching the PowerShell fallback).
			Sessions.sort_by(|Left, Right| {
				Right
					.Mtime
					.cmp(&Left.Mtime)
					.then_with(|| Left.Name.cmp(&Right.Name))
			});

			for Session in Sessions.into_iter().skip(Keep) {
				Stale.push((Crate.clone(), Session));
			}
		}

		// Size every stale session on the shared bounded worker pool: the
		// directory walks are independent and I/O-latency bound, and the
		// ordered map returns one size per session in the order the sequential
		// loop used, so candidate bytes and the sorted report are identical.
		let Sizes = Hosted::Derivation::Incremental::Parallel_Map(
			&Stale,

			Hosted::Derivation::Incremental::Workers(),

			|_Index, (_Crate, Session)| DirBytes(&Session.Full),
		);

		let mut Candidates: Vec<Candidate> = Vec::new();

		for ((Crate, Session), Bytes) in Stale.into_iter().zip(Sizes) {
			Candidates.push(Candidate {
				Kind: "incremental".to_string(),

				Profile: Some(ProfileName.clone()),

				Crate: Some(Crate),

				Mode: Some(Session.ModeName),

				Name: Session.Name.clone(),

				Bytes,

				MtimeMs: Session.Mtime,

				Path: Session.Full.to_string_lossy().to_string(),

				Selected: false,

				Removed: false,

				Parent: Incremental.clone(),

				Full: Session.Full,

				IsDirectory: true,
			});
		}

		if Candidates.is_empty() {
			continue;
		}

		Candidates.sort_by(|Left, Right| {
			Right
				.Bytes
				.cmp(&Left.Bytes)
				.then_with(|| Left.Name.cmp(&Right.Name))
		});

		Sections.push(SectionReport {
			Kind: "incremental".to_string(),

			Profile: Some(ProfileName.clone()),

			Path: Incremental.to_string_lossy().to_string(),

			Candidates,

			..Default::default()
		});
	}

	Sections
}

/// Scan `<TargetDir>/tmp`; every direct entry is a candidate (the directory
/// itself is kept).
fn Scan_Temp(TargetDir: &Path) -> Option<SectionReport> {

	let Temp = TargetDir.join("tmp");

	if !Is_Real_Dir(&Temp) {
		return None;
	}

	let Ok(Entries) = std::fs::read_dir(&Temp) else {
		return None;
	};

	let mut Discovered: Vec<(String, PathBuf, bool, u64)> = Vec::new();

	for Entry in Entries.filter_map(Result::ok) {
		let Ok(FileType) = Entry.file_type() else {
			continue;
		};

		if FileType.is_symlink() {
			continue;
		}

		let Full = Entry.path();

		let Name = Entry.file_name().to_string_lossy().to_string();

		if Name.is_empty()

			|| Name == "."
			|| Name == ".."
			|| Name.contains('/')

			|| Name.contains('\\')

		{
			continue;
		}

		let IsDirectory = FileType.is_dir();

		let Mtime = Mtime_Ms(&Full);

		Discovered.push((Name, Full, IsDirectory, Mtime));
	}

	let Sizes = Hosted::Derivation::Incremental::Parallel_Map(
		&Discovered,

		Hosted::Derivation::Incremental::Workers(),

		|_Index, (_Name, Full, IsDirectory, _Mtime)| {
			if *IsDirectory {
				DirBytes(Full)
			} else {
				std::fs::symlink_metadata(Full)
					.map(|Each| Each.len())
					.unwrap_or(0)
			}
		},
	);

	let mut Candidates: Vec<Candidate> = Vec::new();

	for ((Name, Full, IsDirectory, Mtime), Bytes) in
		Discovered.into_iter().zip(Sizes)

	{
		Candidates.push(Candidate {
			Kind: "temp".to_string(),

			Profile: None,

			Crate: None,

			Mode: None,

			Name,

			Bytes,

			MtimeMs: Mtime,

			Path: Full.to_string_lossy().to_string(),

			Selected: false,

			Removed: false,

			Parent: Temp.clone(),

			Full,

			IsDirectory,
		});
	}

	if Candidates.is_empty() {
		return None;
	}

	Candidates.sort_by(|Left, Right| {
		Right.Bytes.cmp(&Left.Bytes).then_with(|| Left.Name.cmp(&Right.Name))
	});

	Some(SectionReport {
		Kind: "temp".to_string(),

		Profile: None,

		Path: Temp.to_string_lossy().to_string(),

		Candidates,

		..Default::default()
	})
}

/// Scan `<TargetDir>/build-reactor` as one rebuildable cache candidate.
fn Scan_Cache(TargetDir: &Path) -> Option<SectionReport> {

	let Cache = TargetDir.join("build-reactor");

	if !Is_Real_Dir(&Cache) {
		return None;
	}

	let Bytes = DirBytes(&Cache);

	let Mtime = Mtime_Ms(&Cache);

	let Candidate = Candidate {
		Kind: "cache".to_string(),

		Profile: None,

		Crate: None,

		Mode: None,

		Name: "build-reactor".to_string(),

		Bytes,

		MtimeMs: Mtime,

		Path: Cache.to_string_lossy().to_string(),

		Selected: false,

		Removed: false,

		Parent: TargetDir.to_path_buf(),

		Full: Cache.clone(),

		IsDirectory: true,
	};

	Some(SectionReport {
		Kind: "cache".to_string(),

		Profile: None,

		Path: Cache.to_string_lossy().to_string(),

		Candidates: vec![Candidate],

		..Default::default()
	})
}

/// Re-validate one candidate and remove it through the trash directory:
/// atomic rename first, recursive removal second.
fn Remove_Candidate(
	TargetDir: &Path,

	Candidate: &Candidate,

	RunDir: &Path,

	Seq: u64,
) -> Result<(), String> {

	if Candidate.Name.is_empty()

		|| Candidate.Name == "."
		|| Candidate.Name == ".."
		|| Candidate.Name.contains('/')

		|| Candidate.Name.contains('\\')

		|| Candidate.Name.contains(':')

	{
		return Err(format!(
			"refusing unsafe candidate name: {:?}",

			Candidate.Name
		));
	}

	if Candidate.Full.parent() != Some(Candidate.Parent.as_path())

		|| Candidate.Full.file_name().and_then(|Each| Each.to_str())

			!= Some(Candidate.Name.as_str())

	{
		return Err(format!(
			"refusing candidate outside its expected parent: {}",

			Candidate.Full.display()
		));
	}

	if !Candidate.Full.starts_with(TargetDir) {
		return Err(format!(
			"refusing candidate outside target directory: {}",

			Candidate.Full.display()
		));
	}

	match Candidate.Kind.as_str() {
		"incremental" => {
			if Candidate.Parent.file_name().and_then(|Each| Each.to_str())

				!= Some("incremental")

			{
				return Err(format!(
					"refusing incremental candidate with unexpected parent: {}",

					Candidate.Full.display()
				));
			}
		},

		"temp" => {
			if Candidate.Parent != TargetDir.join("tmp") {
				return Err(format!(
					"refusing temp candidate with unexpected parent: {}",

					Candidate.Full.display()
				));
			}
		},

		"cache" => {
			if Candidate.Parent != TargetDir
				|| Candidate.Name != "build-reactor"
			{
				return Err(format!(
					"refusing cache candidate outside build-reactor: {}",

					Candidate.Full.display()
				));
			}
		},

		Other => {
			return Err(format!("refusing unknown candidate kind: {Other}"));
		},
	}

	let Metadata = match std::fs::symlink_metadata(&Candidate.Full) {
		Ok(Metadata) => Metadata,

		Err(Cause) => {
			return Err(format!(
				"cannot inspect {}: {Cause}",

				Candidate.Full.display()
			));
		},
	};

	if Metadata.file_type().is_symlink() {
		return Err(format!(
			"refusing to remove symlink or reparse point: {}",

			Candidate.Full.display()
		));
	}

	if Metadata.file_type().is_dir() != Candidate.IsDirectory {
		return Err(format!(
			"refusing to remove {}: entry type changed since scan",

			Candidate.Full.display()
		));
	}

	let Tombstone = RunDir.join(format!("{Seq:06}-{}", Candidate.Name));

	if Tombstone.exists() {
		return Err(format!(
			"trash entry already exists: {}",

			Tombstone.display()
		));
	}

	std::fs::rename(&Candidate.Full, &Tombstone).map_err(|Cause| {
		format!(
			"failed to stage {} for removal: {Cause}",

			Candidate.Full.display()
		)
	})?;

	Remove_Path(&Tombstone).map_err(|Cause| {
		format!(
			"staged {} at {}, but cleanup failed: {Cause}",

			Candidate.Full.display(),

			Tombstone.display()
		)
	})
}

/// Remove one already-staged tombstone (directory or file; never follows a
/// symlink).
fn Remove_Path(Path: &Path) -> std::io::Result<()> {

	let Metadata = std::fs::symlink_metadata(Path)?;

	if Metadata.file_type().is_dir() && !Metadata.file_type().is_symlink() {
		std::fs::remove_dir_all(Path)
	} else {
		std::fs::remove_file(Path)
	}
}

/// True when `Path` is a real directory (not a symlink/reparse point).
fn Is_Real_Dir(Path: &Path) -> bool {

	std::fs::symlink_metadata(Path)
		.map(|Each| Each.file_type().is_dir() && !Each.file_type().is_symlink())
		.unwrap_or(false)
}

/// Modification time in milliseconds since the Unix epoch (0 when unknown).
fn Mtime_Ms(Path: &Path) -> u64 {

	std::fs::symlink_metadata(Path)
		.and_then(|Each| Each.modified())
		.ok()
		.map(Hosted::Time::Unix_Millis::Fn)
		.unwrap_or(0)
}

/// Bytes as MiB.
fn MiB(Bytes: u64) -> f64 { Bytes as f64 / 1024.0 / 1024.0 }

/// Recursively sum file sizes below `Path`, skipping symlinks and vanished
/// entries.
fn DirBytes(Path: &Path) -> u64 {

	let mut Total = 0u64;

	let mut Stack: Vec<PathBuf> = vec![Path.to_path_buf()];

	while let Some(Current) = Stack.pop() {
		let Ok(Entries) = std::fs::read_dir(&Current) else {
			continue;
		};

		for Entry in Entries.filter_map(Result::ok) {
			let Ok(FileType) = Entry.file_type() else {
				continue;
			};

			if FileType.is_symlink() {
				continue;
			}

			let Full = Entry.path();

			if FileType.is_dir() {
				Stack.push(Full);
			} else if let Ok(Metadata) = Entry.metadata() {
				Total = Total.saturating_add(Metadata.len());
			}
		}
	}

	Total
}

/// Internal incremental-scan state for one discovered session directory
/// (full path, name, mtime, mode). Not a domain row or Container body.
struct Session {

	Full: PathBuf,

	Name: String,

	Mtime: u64,

	ModeName: String,
}

/// Final summary line for the report message.
fn Summarize(Report: &Report, Options: &Options) -> String {

	let Mode = match Options.Apply {
		true => "PRUNE",

		false => "DRY-RUN",
	};

	let Unit = match Options.Scope {
		Scope::Incremental => "session(s)",

		_ => "item(s)",
	};

	let mut Line = match Options.Apply {
		true => {
			format!(
				"{Mode}: removed {} {Unit}, {:.1} MiB across {}",

				Report.Removed,

				MiB(Report.RemovedBytes),

				Scope_Summary(Report, Options)
			)
		},

		false => {
			format!(
				"{Mode}: {:.1} MiB reclaimable across {}; pass --Apply to delete",

				MiB(Report.SelectedBytes),

				Scope_Summary(Report, Options)
			)
		},
	};

	if let Some(Budget) = Report.BudgetBytes {
		if let Some(Projected) = Report.ProjectedBytes {
			let Met = Report.BudgetMet.unwrap_or(false);

			let _ = write!(
				Line,

				"; budget {:.1} MiB, projected {:.1} MiB ({})",

				MiB(Budget),

				MiB(Projected),

				if Met { "budget met" } else { "budget not met" }
			);

			if !Met {
				Line.push_str(": lower --Keep or clean other target variants");
			}
		}
	}

	if Report.Failed > 0 {
		let _ = write!(Line, "; {} failed", Report.Failed);
	}

	Line
}

/// Names of the scopes that contributed a section, for the summary line.
fn Scope_Summary(Report: &Report, Options: &Options) -> String {

	if Report.Sections.is_empty() {
		return "no candidates".to_string();
	}

	match Options.Scope {
		Scope::Incremental => {
			let Profiles: Vec<String> = Report
				.Sections
				.iter()
				.filter_map(|Each| Each.Profile.clone())
				.collect();

			if Profiles.is_empty() {
				"no profiles".to_string()
			} else {
				Profiles.join(", ")
			}
		},

		Scope::Temp => "tmp".to_string(),

		Scope::Cache => "build-reactor".to_string(),

		Scope::All => "incremental, tmp, build-reactor".to_string(),
	}
}

/// Print the human report. The display list is capped; the summary counts and
/// the deletion set are not.
fn Print_Report(Report: &Report, Options: &Options) {

	if Report.Refused || (Report.ExitCode != 0 && Report.Sections.is_empty()) {
		eprintln!("{}", Report.Message);

		for Error in &Report.Errors {
			eprintln!("  {Error}");
		}

		return;
	}

	let Mode = match Options.Apply {
		true => "PRUNE",

		false => "DRY-RUN",
	};

	for Section in &Report.Sections {
		match Section.Kind.as_str() {
			"incremental" => {
				println!(
					"\n[{Mode}] {}/incremental: {} stale session(s), {:.1} MiB reclaimable (keep newest {} per crate)",

					Section.Profile.clone().unwrap_or_default(),

					Section.CandidateCount,

					MiB(Section.CandidateBytes),

					Report.Keep
				);
			},

			"temp" => {
				println!(
					"\n[{Mode}] tmp: {} stale entry(ies), {:.1} MiB reclaimable",

					Section.CandidateCount,

					MiB(Section.CandidateBytes)
				);
			},

			"cache" => {
				println!(
					"\n[{Mode}] build-reactor: {} stale entry(ies), {:.1} MiB reclaimable",

					Section.CandidateCount,

					MiB(Section.CandidateBytes)
				);
			},

			Other => {
				println!(
					"\n[{Mode}] {Other}: {} stale entry(ies), {:.1} MiB reclaimable",

					Section.CandidateCount,

					MiB(Section.CandidateBytes)
				);
			},
		}

		let Shown = Section.Candidates.len().min(Display_Limit);

		for Item in Section.Candidates.iter().take(Display_Limit) {
			let Suffix = if Item.Selected {
				String::new()
			} else {
				"  [kept: budget]".to_string()
			};

			match Section.Kind.as_str() {
				"incremental" => {
					println!(
						"  {:>8} MiB  {}  {}  ({}){Suffix}",

						format!("{:.1}", MiB(Item.Bytes)),

						Item.Crate.clone().unwrap_or_default(),

						Item.Name,

						Item.Mode.clone().unwrap_or_default()
					);
				},

				_ => {
					println!(
						"  {:>8} MiB  {}{Suffix}",

						format!("{:.1}", MiB(Item.Bytes)),

						Item.Name
					);
				},
			}
		}

		if Section.Candidates.len() > Shown {
			println!(
				"  ... and {} more (use --JSON for the full list)",

				Section.Candidates.len() - Shown
			);
		}
	}

	if !Report.Message.is_empty() {
		println!("\n{}", Report.Message);
	}

	for Error in &Report.Errors {
		eprintln!("  {Error}");
	}
}

/// Names of running build processes this cleanup must not race. The current
/// process is excluded so a Maintain invocation does not refuse on itself.
#[cfg(windows)]
fn ActiveProcesses() -> Vec<String> {

	use std::os::windows::process::CommandExt;

	let Ok(Output) = Command::new("tasklist")
		.args(["/FO", "CSV", "/NH"])
		.creation_flags(0x0800_0000)
		.output()

	else {
		return Vec::new();
	};

	let Text = String::from_utf8_lossy(&Output.stdout);

	Parse_Windows_Tasklist(&Text, std::process::id())
}

/// Parse `tasklist /FO CSV /NH` rows into watched process labels, excluding
/// `OwnPID`. Pure so the self-exclusion rule is testable without spawning
/// anything.
fn Parse_Windows_Tasklist(Text: &str, OwnPID: u32) -> Vec<String> {

	let Watched = ["cargo.exe", "rustc.exe", "maintain.exe", "rest.exe"];

	let mut Found = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let mut Columns = Trimmed.trim_matches('"').split("\",\"");

		let Name = Columns.next().unwrap_or("").to_lowercase();

		if !Watched.contains(&Name.as_str()) {
			continue;
		}

		let PID =
			Columns.next().and_then(|Each| Each.trim().parse::<u32>().ok());

		if PID == Some(OwnPID) {
			continue;
		}

		Found.push(match PID {
			Some(PID) => format!("{Name}({PID})"),

			None => Name,
		});
	}

	Found
}

/// Names of running build processes this cleanup must not race.
#[cfg(not(windows))]
fn ActiveProcesses() -> Vec<String> {

	let OwnPID = std::process::id();

	let Ok(Output) =
		Command::new("ps").args(["-A", "-o", "pid=,comm="]).output()

	else {
		return Vec::new();
	};

	let Text = String::from_utf8_lossy(&Output.stdout);

	Parse_Ps(&Text, OwnPID)
}

/// Parse `ps -A -o pid=,comm=` rows into watched process labels, excluding
/// `OwnPID`. Pure for deterministic tests.
#[cfg(not(windows))]
fn Parse_Ps(Text: &str, OwnPID: u32) -> Vec<String> {

	let Watched = ["cargo", "rustc", "maintain", "rest"];

	let mut Found = Vec::new();

	for Line in Text.lines() {
		let mut Parts = Line.trim().splitn(2, char::is_whitespace);

		let Some(PID) = Parts.next().and_then(|Each| Each.parse::<u32>().ok())

		else {
			continue;
		};

		if PID == OwnPID {
			continue;
		}

		let Command = Parts.next().unwrap_or("").trim();

		let Name = Command.rsplit('/').next().unwrap_or("").to_lowercase();

		if Watched.contains(&Name.as_str()) {
			Found.push(format!("{name}({pid})", name = Name, pid = PID));
		}
	}

	Found
}

#[cfg(test)]
#[path = "PruneIncremental/Tests.rs"]
mod Tests;

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
