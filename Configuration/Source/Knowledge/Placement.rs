//! # Knowledge::Placement: apply the declared build placements
//!
//! ## Contract
//!
//! - `Fn(Store) -> Result<usize, String>`: reads `Placement` rows, seeds
//!   `Placement::Defaults()` when the table is empty, copies each active row's
//!   `From` to `To` (creating parent directories), journals the touched rows as
//!   a `Reduction`, and returns how many were placed.
//! - `MUST` treat an empty regime as active, `Key=Value` as environment
//!   equality, and a bare name as set and non-empty.
//! - `MUST` run inside `Store::Family::Txn` so store writes and the journal are
//!   one transaction.
//! - Refuses a missing source for an active placement (mechanism:
//!   `Result`/guard) and a destination or copy failure (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not roll back filesystem copies already made when a later placement
//!   fails; only the store transaction is atomic.
//! - Does not remove a destination when a placement is no longer active.
//! - Does not validate placement rows beyond the source file check.
//!
//! Implementation detail: `Active` is used by `Fn` alone.

use std::path::Path;

/// Whether a placement's regime matches the current environment.
///
/// Empty means every regime; `Key=Value` means the environment variable `Key`
/// must equal `Value`; a bare name means that environment variable must be set
/// and non-empty.
fn Active(Regime:&str) -> bool {
	if Regime.is_empty() {
		return true;
	}

	match Regime.split_once('=') {
		Some((Key, Value)) => {
			std::env::var(Key).map(|Each| Each == Value).unwrap_or(false)
		},

		None => {
			std::env::var(Regime).map(|Each| !Each.is_empty()).unwrap_or(false)
		},
	}
}

/// Apply every active placement in the store, seeding the defaults when the
/// table is empty. Returns how many were placed.
///
/// # Errors
///
/// Returns a message when the store transaction fails, a source is missing, or
/// a parent directory or copy cannot be created or written.
pub fn Fn(Store:&Path) -> Result<usize, String> {
	Store::Family::Txn(Store, || {
		let mut Rows = Store::Placement::Read(Store)?;

		if Rows.is_empty() {
			Rows = Store::Placement::Defaults();

			Store::Placement::Write(Store, &Rows)?;
		}

		let mut Placed = 0usize;

		let mut Touched:Vec<String> = Vec::new();

		for Each in &Rows {
			if !Active(&Each.Regime) {
				continue;
			}

			let From = Path::new(&Each.From);

			let To = Path::new(&Each.To);

			M!(Guard(
				From.is_file(),
				format!(
					"placement `{}`: source {} does not exist",
					Each.Id,
					From.display()
				)
			));

			if let Some(Parent) = To.parent() {
				std::fs::create_dir_all(Parent).map_err(|Cause| {
					format!(
						"placement `{}`: cannot create {}: {Cause}",
						Each.Id,
						Parent.display()
					)
				})?;
			}

			std::fs::copy(From, To).map_err(|Cause| {
				format!(
					"placement `{}`: cannot copy {} -> {}: {Cause}",
					Each.Id,
					From.display(),
					To.display()
				)
			})?;

			Placed += 1;

			Touched.push(format!("{}|{}|{}", Each.Id, Each.From, Each.To));
		}

		let Digest = Projective::File::Digest_Of(&Touched.join(";"));

		Store::Reduction::Append(Store, "Placement::Apply", &Digest, &Touched)?;

		Ok(Placed)
	})
}
