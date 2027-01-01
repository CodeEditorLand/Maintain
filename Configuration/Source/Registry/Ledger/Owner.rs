//! # Registry::Ledger::Owner: one owner row in the generation-ledger view
//!
//! ## Contract
//!
//! - `LedgerOwnerRow`: one owner row of the `Land.Generation/1` ledger (`Name`, `Root`,
//!   `Provides`).
//!
//! ## Limits
//!
//! - A view row only; `Registry::Owners()` owns the source table.

/// One owner row of the generation-ledger view.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LedgerOwnerRow {

	/// Owner name (`Maintain`, `Exchange`, `Common`).
	pub Name:String,

	/// Owner root relative to the Land root (`Element/<Name>`).
	pub Root:String,

	/// Capabilities the owner provides.
	pub Provides:Vec<String>,
}

/// Validates one ledger owner row: Name and Root are required.
pub fn Validate_Owner(Body:&LedgerOwnerRow) -> Result<(), String> {

	if Body.Name.trim().is_empty() || Body.Root.trim().is_empty() {
		return Err(format!(
			"ledger owner `{}`: Name and Root are required",

			Body.Name
		));
	}

	Ok(())
}

// Canonical ledger-owner Container kind (`Body = Struct`).
Common::Define_Notice_Kind!(
	LedgerOwnerKind,

	"LedgerOwner",

	LedgerOwnerRow,

	Columns = ["Name", "Root", "Provides"],

	Validate = Validate_Owner
);

/// Canonical Container row for one ledger owner.
pub type OwnerRow = Common::Notice::Row<LedgerOwnerKind>;

impl LedgerOwnerRow {

	/// Wraps this owner body as one canonical Container row.
	pub fn As_Container(&self) -> OwnerRow {
		OwnerRow::From_Body(format!("Owner/{}", self.Name), self.clone())
	}
}
