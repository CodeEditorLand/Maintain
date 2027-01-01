//! # Registry::Ledger: the owned in-memory generation-ledger view
//!
//! ## Contract
//!
//! - `RegistryLedgerRow`: the `Land.Generation/1` ledger shape (`Schema`,
//!   `Owners`, `Generators`, `Artifacts`, `Findings`, `Overlaps`,
//!   `EmissionExemptions`, `EmissionBaseline`).
//! - `Fn()`: builds the view by decoding `Registry::Projection::Rows()` through
//!   `Registry::Projection::From_Rows`, so the in-memory ledger and the
//!   published `DerivedGenerationRegistry` rows share one projection path. No
//!   file read and no serde round-trip.
//!
//! ## Limits
//!
//! - A read-only in-memory view; the typed tables stay the single owner and
//!   `Registry::Projection` publishes the derived rows for cross-Element
//!   consumers.

pub mod Owner;

pub mod Row;

pub mod Artifact;

pub mod Finding;

pub mod Emission_Exemption;

pub mod Emission_Baseline;

/// The generation ledger view built from the typed registry tables.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegistryLedgerRow {
	/// Ledger schema (`Land.Generation/1`).
	pub Schema: String,

	/// The owner rows.
	pub Owners: Vec<Owner::LedgerOwnerRow>,

	/// The generator rows.
	pub Generators: Vec<Row::LedgerRowRow>,

	/// Declared artifact families that are not discovered from a generator
	/// scan.
	pub Artifacts: Vec<Artifact::LedgerArtifactRow>,

	/// Report-mode overlap findings.
	pub Findings: Vec<Finding::LedgerFindingRow>,

	/// Output paths whose duplicate producer is allowlisted in report mode.
	pub Overlaps: Vec<String>,

	/// Typed exemptions of non-source emission patterns.
	pub EmissionExemptions: Vec<Emission_Exemption::LedgerEmissionExemptionRow>,

	/// Committed per-source/per-pattern manual-emission baseline counts.
	pub EmissionBaseline: Vec<Emission_Baseline::LedgerEmissionBaselineRow>,
}

/// Build the generation-ledger view from the typed registry tables.
pub fn Fn() -> RegistryLedgerRow {
	super::Projection::From_Rows(&super::Projection::Rows())
}

/// Validates one RegistryLedgerRow row: Schema is required.
pub fn Validate_RegistryLedgerRow(
	Body: &RegistryLedgerRow,
) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from(
			"ConfigurationRegistryLedgerRow: Schema is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationRegistryLedgerRow Container kind (`Body = Struct`).
Common::Define_Notice_Kind!(
	RegistryLedgerRowKind,
	"ConfigurationRegistryLedgerRow",
	RegistryLedgerRow,
	Columns = [
		"Schema",
		"Owners",
		"Generators",
		"Artifacts",
		"Findings",
		"Overlaps",
		"EmissionExemptions",
		"EmissionBaseline"
	],
	Validate = Validate_RegistryLedgerRow
);

/// Canonical Container row for one RegistryLedgerRow.
pub type RegistryLedgerRowContainer =
	Common::Notice::Row<RegistryLedgerRowKind>;

impl RegistryLedgerRow {
	/// Wraps this RegistryLedgerRow row as one canonical Container row.
	pub fn As_Container(&self) -> RegistryLedgerRowContainer {
		RegistryLedgerRowContainer::From_Body(
			format!("ConfigurationRegistryLedgerRow:{}", self.Schema),
			self.clone(),
		)
	}

	/// Projects the owner table as canonical Container rows (1 row = 1 C).
	pub fn Owner_Rows(&self) -> Vec<Owner::OwnerRow> {
		self.Owners.iter().map(|Each| Each.As_Container()).collect()
	}

	/// Projects the generator table as canonical Container rows (1 row = 1 C).
	pub fn Generator_Rows(&self) -> Vec<Row::GeneratorRow> {
		self.Generators.iter().map(|Each| Each.As_Container()).collect()
	}

	/// Projects the artifact table as canonical Container rows (1 row = 1 C).
	pub fn Artifact_Rows(&self) -> Vec<Artifact::ArtifactRow> {
		self.Artifacts.iter().map(|Each| Each.As_Container()).collect()
	}

	/// Projects the finding table as canonical Container rows (1 row = 1 C).
	pub fn Finding_Rows(&self) -> Vec<Finding::FindingRow> {
		self.Findings.iter().map(|Each| Each.As_Container()).collect()
	}
}
