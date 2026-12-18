//! # Knowledge::Placement: apply the declared build placements
//!
//! ## What this is
//!
//! The reducer that reads `Placement` rows, keeps the ones whose `Regime`
//! matches the current environment, copies each `From` to its `To` (creating
//! parent directories) and journals the run as a `Reduction`. The rows are
//! seeded from `Placement::Defaults()` when the table is empty.
//!
//! ## Why it exists
//!
//! Build scripts carried ad-hoc `existsSync`/`copyFile` blocks beside the build
//! they belonged to. A placement is a fact with an owner and a regime, not a
//! line in a bundler hook: the declaration lives in the store, this reducer
//! applies it, and the build only invokes the verb.
//!
//! ## What it refuses
//!
//! - A missing source for an active placement: refused by id and path, never
//!   silently skipped.
//! - A destination that cannot be written: refused with the path.
//! - A partial run: the whole apply is one transaction, so a failure rolls the
//!   journal back with the writes.

use std::path::Path;

/// Whether a placement's regime matches the current environment.
///
/// Empty means every regime; `Key=Value` means the environment variable `Key`
/// must equal `Value`.
fn Active(Regime:&str) -> bool {
	if Regime.is_empty() {
		return true;
	}

	match Regime.split_once('=') {
		Some((Key, Value)) => {
			std::env::var(Key).map(|Each| Each == Value).unwrap_or(false)
		},

		None => std::env::var(Regime).map(|Each| !Each.is_empty()).unwrap_or(false),
	}
}

/// Apply every active placement in the store, seeding the defaults when the
/// table is empty. Returns how many were placed.
pub fn Fn(Store:&Path) -> Result<usize, String> {
	crate::Knowledge::Placement::Txn(Store, || {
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

			if !From.is_file() {
				return Err(format!(
					"placement `{}`: source {} does not exist",
					Each.Id,
					From.display()
				));
			}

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

		let Digest = Store::Model::Digest_Of(&Touched.join(";"));

		Store::Reduction::Append(Store, "Placement::Apply", &Digest, &Touched)?;

		Ok(Placed)
	})
}

/// Run the apply inside the store's one write transaction.
mod Txn {
	pub fn Fn<T>(
		Store:&std::path::Path,

		Work:impl FnOnce() -> Result<T, String>,
	) -> Result<T, String> {
		Store::Family::Txn(Store, Work)
	}
}
