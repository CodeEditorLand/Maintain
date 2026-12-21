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
//! - When the store is locked by another process (e.g. `Rest Server` holds
//!   `Knowledge.redb` during a concurrent build), `Fn` MUST fall back to a
//!   read-only snapshot copy of the store: read the `Placement` rows from the
//!   snapshot, apply the file copies, attempt the journal best-effort, and
//!   return success rather than failing the Sky build's `astro:build:done`
//!   `Maintain Place` call (never kills the lock holder).
//! - Refuses a missing source for an active placement (mechanism:
//!   `Result`/guard) and a destination or copy failure (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not roll back filesystem copies already made when a later placement
//!   fails; only the store transaction is atomic.
//! - Does not remove a destination when a placement is no longer active.
//! - Does not validate placement rows beyond the source file check.
//! - In the snapshot fallback the journal append is best-effort: if the live
//!   store is still locked the placement runs without a `Placement::Apply`
//!   reduction.
//!
//! Implementation detail: `Active` is used by `Fn` alone.

use std::path::{Path, PathBuf};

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

/// Whether a store error is the redb file-lock refusal.
fn Locked(Cause:&str) -> bool {
	Cause.contains("Database already open")
		|| Cause.contains("Cannot acquire lock")
		|| Cause.to_lowercase().contains("lock")
}

/// Apply the active placement rows; returns `(placed, touched)`.
fn Apply(
	Rows:&[Store::Placement::Type],
) -> Result<(usize, Vec<String>), String> {
	let mut Placed = 0usize;

	let mut Touched:Vec<String> = Vec::new();

	for Each in Rows {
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

	Ok((Placed, Touched))
}

/// Copy the store to a sibling snapshot path so it can be read while another
/// process holds the write lock; returns the snapshot path.
fn Snapshot(Store:&Path) -> Result<PathBuf, String> {
	let Name = format!(
		".{}.place-{}.snapshot",
		Store
			.file_name()
			.map(|Each| Each.to_string_lossy().into_owned())
			.unwrap_or_else(|| "store".to_string()),
		std::process::id()
	);

	let At = Store.with_file_name(Name);

	std::fs::copy(Store, &At).map_err(|Cause| {
		format!(
			"placement: cannot snapshot {} to {}: {Cause}",
			Store.display(),
			At.display()
		)
	})?;

	Ok(At)
}

/// Apply the placements through a read-only snapshot when the live store is
/// locked by another process (e.g. `Rest Server`). Journal append is
/// best-effort; the snapshot is always removed.
fn Fallback(Store:&Path) -> Result<usize, String> {
	let Snapshot = Snapshot(Store)?;

	let Result = (|| {
		let mut Rows = Store::Placement::Read(&Snapshot)?;

		if Rows.is_empty() {
			Rows = Store::Placement::Defaults();
		}

		let (Placed, Touched) = Apply(&Rows)?;

		let Digest = Projective::File::Digest_Of(&Touched.join(";"));

		let _ = Store::Reduction::Append(
			Store,
			"Placement::Apply",
			&Digest,
			&Touched,
		);

		Ok(Placed)
	})();

	let _ = std::fs::remove_file(&Snapshot);

	Result
}

/// Apply every active placement in the store, seeding the defaults when the
/// table is empty. Returns how many were placed.
///
/// # Errors
///
/// Returns a message when the store transaction fails (other than a lock held
/// by another process), a source is missing, or a parent directory or copy
/// cannot be created or written.
pub fn Fn(Store:&Path) -> Result<usize, String> {
	// R17: with `Knowledge.redb` absent the declared placements are applied
	// from the compiled-in defaults without opening or creating the store.
	if crate::Build::Export::Absent(Store) {
		let Rows = Store::Placement::Defaults();

		let (Placed, _Touched) = Apply(&Rows)?;

		println!(
			"note: placement store absent ({}); {} placement(s) applied from \
			 defaults",
			Store.display(),
			Placed
		);

		return Ok(Placed);
	}

	match Store::Family::Txn(Store, || {
		let mut Rows = Store::Placement::Read(Store)?;

		if Rows.is_empty() {
			Rows = Store::Placement::Defaults();

			Store::Placement::Write(Store, &Rows)?;
		}

		let (Placed, Touched) = Apply(&Rows)?;

		let Digest = Projective::File::Digest_Of(&Touched.join(";"));

		Store::Reduction::Append(Store, "Placement::Apply", &Digest, &Touched)?;

		Ok(Placed)
	}) {
		Ok(Count) => Ok(Count),

		Err(Cause) if Locked(&Cause) => Fallback(Store),

		Err(Cause) => Err(Cause),
	}
}
