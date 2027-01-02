//! # Tools::TauriSurface::Permission::Row::RedundantGrant: one grant implied by a listed `default` aggregate.
//!
//! ## Contract
//!
//! - `Struct`: One grant implied by a listed `default` aggregate.
//! - `Fn`: validates one row body (wired through
//!   `Common::Define_Notice_Kind!`).
//! - `Type`: the canonical `RedundantGrantKind` Container row; `As_Container`
//!   wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// One grant implied by a listed `default` aggregate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The redundant permission.
	pub Permission: String,

	/// The aggregate that already implies it.
	pub Aggregate: String,
}

/// Validates one RedundantGrant row: Permission is required.
pub fn Fn(Body: &Struct) -> Result<(), String> {
	if Body.Permission.trim().is_empty() {
		return Err(String::from(
			"ConfigurationRedundantGrant: Permission is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationRedundantGrant Container kind (`Body =
// RedundantGrant`).
Common::Define_Notice_Kind!(
	RedundantGrantKind,
	"ConfigurationRedundantGrant",
	Struct,
	Columns = ["Permission", "Aggregate"],
	Validate = Fn
);

/// Canonical Container row for one RedundantGrant.
pub type Type = Common::Notice::Row<RedundantGrantKind>;

impl Struct {
	/// Wraps this RedundantGrant row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("ConfigurationRedundantGrant:{}", self.Permission),
			self.clone(),
		)
	}
}
