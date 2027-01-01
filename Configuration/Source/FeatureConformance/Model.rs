//! # FeatureConformance::Model: typed feature x strategy x flavor matrix
//!
//! ## Contract
//!
//! - `Matrix`: the serializable output of the conformance derivation: the 96
//!   resolved profile rows, one row per FeatureCore feature and capability with
//!   its 16 plan x flavor cells, the explicit per-profile assignments, the
//!   omission policy rows, the Legacy/Reactor parity rows, the behavior-loss
//!   regressions against the committed baseline, the structural invariants, the
//!   findings, the summary counts and the content digest.
//! - `Baseline`: the compact behavior-loss ratchet projection: one row per
//!   feature/capability x plan x flavor with the baseline availability,
//!   strategy and selection, persisted as the generated typed Rust projection
//!   at `Contract::BaselinePath`. `Baseline::Diff` reports lost, dropped,
//!   default-lost and degraded cells.
//! - `Plan` is the strategy axis (`Legacy` = non-Reactor, `Reactor`), `Flavor`
//!   is the eight-way build flavor axis, and `Availability`/`Selection` are the
//!   FeatureCore classification labels recorded for every profile.
//!
//! ## Limits
//!
//! - Holds data only; `Compute` owns the join and classification, `Validate`
//!   owns the invariant and finding decisions, `Render` owns serialization.

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

/// Schema tag of the generated conformance matrix.
pub const Schema: &str = "land.feature-conformance-matrix/1";

/// Schema tag of the behavior-loss baseline ratchet.
pub const Baseline_Schema: &str = "land.feature-conformance-baseline/1";

/// Strategy axis: non-Reactor (legacy inline paths) or Reactor.
#[derive(
	Clone,
	Copy,
	Debug,
	Serialize,
	Deserialize,
	PartialEq,
	Eq,
	PartialOrd,
	Ord,
	Hash,
)]
pub enum Plan {
	Legacy,

	Reactor,
}

impl Plan {
	pub fn Label(self) -> &'static str {
		match self {
			Plan::Legacy => "Legacy",

			Plan::Reactor => "Reactor",
		}
	}

	pub fn All() -> [Plan; 2] { [Plan::Legacy, Plan::Reactor] }
}

/// Build flavor axis: the eight flavors every feature and capability is
/// classified across. `Electron` is the legacy Electron-compat shim flavor on
/// Tauri: the packages are Tauri-built Mountain binaries with Electron-shaped
/// globals, polyfills and Tauri-event transport; no profile runs Electron.
#[derive(
	Clone,
	Copy,
	Debug,
	Serialize,
	Deserialize,
	PartialEq,
	Eq,
	PartialOrd,
	Ord,
	Hash,
)]
pub enum Flavor {
	Tauri,

	/// Legacy Electron-compat shim on Tauri (Tauri-built Mountain package).
	Electron,

	RestNode,

	RestBrowser,

	Headless,

	Embedded,

	Minimal,

	GroveWASMWorker,
}

impl Flavor {
	pub fn Label(self) -> &'static str {
		match self {
			Flavor::Tauri => "Tauri",

			Flavor::Electron => "Electron",

			Flavor::RestNode => "RestNode",

			Flavor::RestBrowser => "RestBrowser",

			Flavor::Headless => "Headless",

			Flavor::Embedded => "Embedded",

			Flavor::Minimal => "Minimal",

			Flavor::GroveWASMWorker => "GroveWASMWorker",
		}
	}

	pub fn All() -> [Flavor; 8] {
		[
			Flavor::Tauri,
			Flavor::Electron,
			Flavor::RestNode,
			Flavor::RestBrowser,
			Flavor::Headless,
			Flavor::Embedded,
			Flavor::Minimal,
			Flavor::GroveWASMWorker,
		]
	}

	pub fn Parse(Label: &str) -> Option<Flavor> {
		Flavor::All().into_iter().find(|Each| Each.Label() == Label)
	}
}

/// One resolved profile row of the conformance matrix.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProfileRow {
	pub Name: String,

	pub Base: String,

	pub Plan: Plan,

	pub Flavor: Flavor,

	pub CargoProfile: String,

	pub Shell: String,

	pub Workbench: String,

	pub ExtensionHost: String,

	pub Transport: String,

	pub Features: Vec<String>,

	pub Tiers: BBTreeMap<String, String>,

	pub AvailableFeatures: usize,

	pub TotalFeatures: usize,

	pub AvailableCapabilities: usize,

	pub TotalCapabilities: usize,
}

/// One feature/capability assignment for one profile.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssignmentRow {
	pub Availability: String,

	pub Strategy: String,

	pub Selection: String,
}

/// The explicit feature and capability classification of one profile.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProfileAssignment {
	pub Profile: String,

	pub Plan: Plan,

	pub Flavor: Flavor,

	pub Features: BBTreeMap<String, AssignmentRow>,

	pub Capabilities: BBTreeMap<String, AssignmentRow>,
}

/// One feature/capability x plan x flavor conformance cell.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CellRow {
	pub Plan: Plan,

	pub Flavor: Flavor,

	/// Aggregated availability label of the available profiles, or
	/// `Unavailable`/`Unclassified`.
	pub Availability: String,

	/// Strategy labels of the available profiles (sorted, joined with `+`),
	/// or the registry strategy when the cell is unavailable.
	pub Strategy: String,

	/// `Default`, `OptIn`, `Mixed`, `Unavailable` or `Unclassified`.
	pub Selection: String,

	/// Registry policy when available; omission policy when unavailable.
	pub Policy: String,

	pub Reason: String,

	pub Profiles: usize,

	pub Available: usize,

	/// Profiles of this plan x flavor where the feature/capability is not
	/// available; empty when the whole cell is available.
	pub MissingProfiles: Vec<String>,
}

/// One FeatureCore feature row with its 16 conformance cells. The full
/// declaration (implementation refs, availability constraints, provenance,
/// test hooks) stays in `FeatureCore::Model::FeatureDef`; this projection
/// carries only the identity needed to key conformance and the classification
/// inputs (`Strategy`, `Policy`, `Requires`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FeatureRow {
	/// Unique conformance key: the FeatureCore ID when it is globally unique,
	/// otherwise `Owner::ID` (two owners may declare the same Cargo feature
	/// name, for example `TestStage` in Rest and Maintain).
	pub Key: String,

	pub ID: String,

	pub Owner: String,

	pub Strategy: String,

	pub Policy: String,

	pub Requires: Vec<String>,

	pub Cells: Vec<CellRow>,
}

/// One FeatureCore capability (tier) row with its 16 conformance cells. The
/// full declaration stays in `FeatureCore::Model::CapabilityDef`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CapabilityRow {
	/// Unique conformance key (`Tier.<Name>`).
	pub Key: String,

	pub ID: String,

	pub Name: String,

	pub Default: String,

	pub Values: Vec<String>,

	pub Strategy: String,

	pub Cells: Vec<CellRow>,
}

/// One unavailable feature/capability x plan x flavor cell with its omission
/// policy.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct OmissionRow {
	pub Kind: String,

	pub ID: String,

	pub Plan: Plan,

	pub Flavor: Flavor,

	pub Policy: String,

	pub Reason: String,

	pub Profiles: usize,
}

/// One Legacy/Reactor parity row for a feature/capability x flavor.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ParityRow {
	pub Kind: String,

	pub ID: String,

	pub Flavor: Flavor,

	pub Legacy: String,

	pub Reactor: String,

	pub Status: String,

	pub Policy: String,
}

/// One behavior-loss regression against the committed baseline.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegressionRow {
	pub Kind: String,

	pub ID: String,

	pub Plan: Plan,

	pub Flavor: Flavor,

	pub Baseline: String,

	pub Current: String,

	pub Status: String,

	pub Reason: String,
}

/// One structural invariant.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct InvariantRow {
	pub ID: String,

	pub Ok: bool,

	pub Detail: String,
}

/// One finding raised by the conformance derivation.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FindingRow {
	pub Severity: String,

	pub Code: String,

	pub Message: String,

	pub Subject: String,
}

/// Summary counts of the matrix.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CountsRow {
	pub Profiles: usize,

	pub Features: usize,

	pub Capabilities: usize,

	pub Cells: usize,

	pub Assignments: usize,

	pub Available: usize,

	pub Unavailable: usize,

	pub Default: usize,

	pub OptIn: usize,

	pub Omissions: usize,

	pub Unclassified: usize,

	pub Regressions: usize,

	pub Errors: usize,

	pub Warnings: usize,
}

/// The complete feature x strategy x flavor conformance matrix.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Matrix {
	pub Schema: String,

	pub Domain: String,

	pub Version: String,

	pub Profiles: Vec<ProfileRow>,

	pub Features: Vec<FeatureRow>,

	pub Capabilities: Vec<CapabilityRow>,

	pub Assignments: Vec<ProfileAssignment>,

	pub Omissions: Vec<OmissionRow>,

	pub Parity: Vec<ParityRow>,

	pub Regressions: Vec<RegressionRow>,

	pub Invariants: Vec<InvariantRow>,

	pub Findings: Vec<FindingRow>,

	pub Counts: CountsRow,

	pub Digest: String,
}

impl Matrix {
	/// Whether every structural invariant holds.
	pub fn Ok(&self) -> bool { self.Invariants.iter().all(|Each| Each.Ok) }

	/// Error-severity findings.
	pub fn Errors(&self) -> Vec<&FindingRow> {
		self.Findings.iter().filter(|Each| Each.Severity == "Error").collect()
	}
}

/// One behavior-loss baseline row.
#[derive(Clone, Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct BaselineCell {
	pub Kind: String,

	pub ID: String,

	pub Plan: Plan,

	pub Flavor: Flavor,

	pub Availability: String,

	pub Strategy: String,

	pub Selection: String,
}

/// The compact behavior-loss ratchet projection of a matrix.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Baseline {
	pub Schema: String,

	pub Domain: String,

	pub Version: String,

	pub Cells: Vec<BaselineCell>,

	pub Digest: String,
}

/// One keyed lookup of a cell inside a matrix.
pub fn Find_Cell<'Matrix>(
	Matrix: &'Matrix Matrix,

	Kind: &str,

	ID: &str,

	Plan: Plan,

	Flavor: Flavor,
) -> Option<&'Matrix CellRow> {
	let Rows = match Kind {
		"Feature" => {
			Matrix
				.Features
				.iter()
				.find(|Each| Each.Key == ID)
				.map(|Each| &Each.Cells)
		},

		"Capability" => {
			Matrix
				.Capabilities
				.iter()
				.find(|Each| Each.Key == ID)
				.map(|Each| &Each.Cells)
		},

		_ => None,
	}?;

	Rows.iter().find(|Each| Each.Plan == Plan && Each.Flavor == Flavor)
}
