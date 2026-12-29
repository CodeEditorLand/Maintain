//! # Gate::Check::Surface::Implementation_State_Check: The stored implementation-state rows equal a fresh derivation.
//!
//! ## Contract
//!
//! - `Fn`: The typed `Derived::ImplementationState` rows in
//!   `Target/Knowledge.redb` equal a fresh
//!   `Derive::Implementation::Derive::Rows` derivation with an empty in-flight
//!   scope; a difference names `Maintain Implementation`.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// The stored implementation-state rows equal a fresh derivation.
pub fn Fn() -> Result<(), String> {
	let LandRoot =
		crate::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Ledger = crate::Derive::Implementation::Derive::Fn::Fn(&LandRoot, &[])?;

	let mut Fresh = crate::Derive::Implementation::Derive::Rows::Fn(&Ledger);

	Fresh.sort_by(|Left, Right| Left.Key.cmp(&Right.Key));

	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Stored = Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::Enum::ImplementationState,
	)
	.map_err(|Why| {
		format!("Maintain Implementation: implementation-state rows: {Why}")
	})?;

	if Stored != Fresh {
		return Err(format!(
			"Maintain Implementation: implementation-state rows differ from \
			 a fresh derivation (stored {}, fresh {})",
			Stored.len(),
			Fresh.len()
		));
	}

	Ok(())
}
