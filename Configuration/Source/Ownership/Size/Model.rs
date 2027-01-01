//! # Ownership::Size::Model: typed artifact size entries, baseline rows and findings
//!
//! ## Contract
//!
//! - `Category`: closed vocabulary of tracked size classes: generated Rust
//!   tables, generated TypeScript tables, manifests, bundles, packages,
//!   databases and shared cache outputs. `Label` is the stable kebab spelling
//!   used by the typed baseline projection; `Parse` rejects unknown labels.
//! - `Category::Tolerance_Basis_Points`: the category's portable relative
//!   regression tolerance from `Contract`.
//! - `Entry`: one measured size row (`Category`, `ID`, `Owner`, `Producer`,
//!   `Bytes`, `Files`) plus the optional relative evaluation and explanation.
//! - `Baseline_Entry` / `Baseline`: typed ratchet rows `(Category, ID, Bytes)`
//!   with schema, domain, version and canonical digest.
//! - `Finding`: one size budget failure (`Kind`, `Category`, `ID`, `Detail`).
//! - `Report`: measured entries, findings, baseline presence and totals.
//!
//! ## Limits
//!
//! - Plain data only; collection lives in `Collect`, evaluation in `Check`,
//!   persistence in `Baseline` and rendering in `Render`.

/// Tracked size class of one artifact or build output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Category {
	/// Generated Rust table or projection.
	GeneratedRust,

	/// Generated TypeScript table or projection.
	GeneratedTypeScript,

	/// Generated manifest, certificate, documentation or auxiliary artifact.
	Manifest,

	/// Built static bundle output directory.
	Bundle,

	/// Built product package part.
	Package,

	/// Knowledge store or other redb database.
	Database,

	/// Shared content-addressed cache output.
	Cache,
}

impl Category {
	/// Every category in deterministic order.
	pub const All: [Category; 7] = [
		Category::GeneratedRust,
		Category::GeneratedTypeScript,
		Category::Manifest,
		Category::Bundle,
		Category::Package,
		Category::Database,
		Category::Cache,
	];

	/// Stable kebab-case label used in baseline rows and reports.
	pub fn Label(self) -> &'static str {
		match self {
			Category::GeneratedRust => "generated-rust",

			Category::GeneratedTypeScript => "generated-typescript",

			Category::Manifest => "manifest",

			Category::Bundle => "bundle",

			Category::Package => "package",

			Category::Database => "database",

			Category::Cache => "cache",
		}
	}

	/// Parse a stable category label; unknown labels are refused.
	pub fn Parse(Label: &str) -> Option<Self> {
		Category::All.into_iter().find(|Each| Each.Label() == Label)
	}

	/// Portable relative regression tolerance for this category, in basis
	/// points.
	pub fn Tolerance_Basis_Points(self) -> u32 {
		match self {
			Category::GeneratedRust | Category::GeneratedTypeScript => {
				super::Contract::Generated_Tolerance_Basis_Points
			},

			Category::Manifest | Category::Bundle | Category::Package => {
				super::Contract::Output_Tolerance_Basis_Points
			},

			Category::Database | Category::Cache => {
				super::Contract::Database_Tolerance_Basis_Points
			},
		}
	}
}

/// One measured size entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
	/// Tracked category.
	pub Category: Category,

	/// Stable identity: producer id for generated categories, path or part id
	/// for path-derived categories.
	pub ID: String,

	/// Owning Element or host, when known.
	pub Owner: String,

	/// Producer id or measurement owner, when known.
	pub Producer: String,

	/// Measured on-disk bytes.
	pub Bytes: u64,

	/// Number of files included in `Bytes`, when the measurement is
	/// file-based.
	pub Files: usize,

	/// Relative evaluation against the baseline, when the baseline has a row.
	pub Evaluation: Option<Hosted::Stage::Budget::Evaluation>,

	/// Whether an explicit allowance explains a relative regression.
	pub Explained: bool,

	/// Human-readable evaluation detail.
	pub Detail: String,
}

/// One row of the typed ratchet baseline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Baseline_Entry {
	/// Tracked category.
	pub Category: Category,

	/// Stable identity matching `Entry::ID`.
	pub ID: String,

	/// Accepted baseline bytes.
	pub Bytes: u64,
}

/// The typed shrink-only size ratchet baseline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Baseline {
	/// Baseline schema tag.
	pub Schema: String,

	/// Baseline domain id.
	pub Domain: String,

	/// Baseline version.
	pub Version: String,

	/// Sorted baseline rows.
	pub Entries: Vec<Baseline_Entry>,

	/// Canonical digest of `Entries`.
	pub Digest: String,
}

/// One size budget finding.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
	/// Finding kind (`SizeRegressionUnexplained`,
	/// `SizeRegressionExceedsAllowance`, `SizeAllowanceInvalid`,
	/// `SizeAllowanceDuplicate`, ...).
	pub Kind: String,

	/// Tracked category.
	pub Category: Category,

	/// Stable entry identity.
	pub ID: String,

	/// Exact detail and remediation.
	pub Detail: String,
}

impl Finding {
	/// Build one finding row.
	pub fn New(
		Kind: &str,

		Category: Category,

		ID: &str,

		Detail: String,
	) -> Self {
		Finding { Kind: Kind.to_string(), Category, ID: ID.to_string(), Detail }
	}
}

/// The derived size report for one Land root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
	/// Report schema tag.
	pub Schema: String,

	/// Whether the typed ratchet baseline was present and valid.
	pub Baseline_Present: bool,

	/// Sorted measured entries with relative evaluation when baseline rows
	/// exist.
	pub Entries: Vec<Entry>,

	/// Sorted budget and allowance findings.
	pub Findings: Vec<Finding>,
}

impl Report {
	/// Total measured bytes by category label.
	pub fn Totals(&self) -> BBTreeMap<&'static str, u64> {
		let mut Out: BBTreeMap<&'static str, u64> = BBTreeMap::new();

		for Entry in &self.Entries {
			*Out.entry(Entry.Category.Label()).or_insert(0) += Entry.Bytes;
		}

		Out
	}
}

use bbtree::unsync::BBTreeMap;
