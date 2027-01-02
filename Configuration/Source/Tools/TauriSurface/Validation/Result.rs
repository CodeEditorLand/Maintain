//! # Tools::TauriSurface::Validation::Result: the read-only validation result for the whole repository.
//!
//! ## Contract
//!
//! - `Struct`: The read-only validation result for the whole repository.
//! - `Type`: the canonical `ValidationKind` Container row; `As_Container` wraps
//!   the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// The read-only validation result for the whole repository.
#[derive(Debug, Clone, Default)]
pub struct Struct {
	/// Hard errors.
	pub Errors: Vec<String>,

	/// Review notes.
	pub Warnings: Vec<String>,

	/// Registered handler count.
	pub RegisteredCommands: usize,

	/// Distinct wire names among registered handlers.
	pub RegisteredWireNames: usize,

	/// Sorted required webview permission identifiers.
	pub RequiredWebviewPermissions: Vec<String>,

	/// Static MIME row count.
	pub MIMERows: usize,

	/// Number of resolved profiles in the per-profile projection.
	pub ProfileCount: usize,

	/// Number of distinct deduplicated profile security surfaces.
	pub ProfileSurfaces: usize,

	/// Whether the generated transport manifest is present.
	pub TransportManifest: bool,

	/// The number of reflected tauriConfig fact rows, when cross-checked.
	pub TauriConfigFactRows: Option<usize>,
}

// Canonical ConfigurationValidation Container kind (`Body = Struct`).
Common::Define_Notice_Kind!(
	ValidationKind,
	"ConfigurationValidation",
	Struct,
	Columns = [
		"Errors",
		"Warnings",
		"RegisteredCommands",
		"RegisteredWireNames",
		"RequiredWebviewPermissions",
		"MIMERows",
		"ProfileCount",
		"ProfileSurfaces",
		"TransportManifest",
		"TauriConfigFactRows"
	]
);

/// Canonical Container row for one Validation.
pub type Type = Common::Notice::Row<ValidationKind>;

impl Struct {
	/// Wraps this Validation row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("ConfigurationValidation:{}", self.RegisteredCommands),
			self.clone(),
		)
	}
}
