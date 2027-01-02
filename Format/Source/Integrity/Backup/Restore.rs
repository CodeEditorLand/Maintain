//! # Format::Integrity::Backup::Restore: write snapshot bytes back through the retry-lock writer
//!
//! ## Contract
//!
//! - `Fn(Entries) -> Result<(), String>`: restore every snapshot through
//!   `crate::Write::Fn`; returns joined failures without stopping at the first
//!   failed file.
//!
//! ## Limits
//!
//! - One leaf of `Format::Integrity::Backup`; the parent module owns the shared
//!   contract.

/// Restore snapshot bytes through the retry-lock writer and return joined failures.
///
/// # Errors
///
/// Returns the joined `path: error` list when any snapshot file could not be written.
pub fn Fn(Entries: &[(std::path::PathBuf, Vec<u8>)]) -> Result<(), String> {
	let mut Errors: Vec<String> = Vec::new();

	for (Path, Bytes) in Entries {
		if let Err(Error) = crate::Write::Fn(Path, Bytes) {
			Errors.push(format!("{}: {}", Path.display(), Error));
		}
	}

	if Errors.is_empty() {
		return Ok(());
	}

	Err(format!(
		"could not restore {} file(s) after external formatter damage: {}",
		Errors.len(),
		Errors.join("; ")
	))
}

#[cfg(test)]
mod Test {
	use super::*;
	use crate::Kind::FormatKindEnum;
	use std::fs;
	use std::path::PathBuf;

	fn Temp_Dir(Name: &str) -> PathBuf {
		let Root = std::env::temp_dir().join(format!(
			"Maintain-Format-Backup-Restore-{Name}-{}",
			std::process::id()
		));

		let _ = fs::remove_dir_all(&Root);

		fs::create_dir_all(&Root).expect("the temporary fixture directory is created");

		Root
	}

	#[test]
	fn RestoresEveryRemainingSnapshotAndReportsEveryFailure() {
		let Root = Temp_Dir("fixtures");

		let Blocked_Path = Root.join("Blocked").join("Gone.rs");

		let Good_Path = Root.join("Good.ts");

		fs::create_dir_all(Blocked_Path.parent().expect("parent"))
			.expect("the blocked parent directory is created");

		fs::write(&Blocked_Path, b"original blocked\n").expect("blocked fixture");

		fs::write(&Good_Path, b"original good\n").expect("good fixture");

		let Snapshot = crate::Integrity::Backup::Take::Fn(&[
			crate::Target::Struct {
				Path: Blocked_Path.clone(),

				Kind: FormatKindEnum::Rust,
			},
			crate::Target::Struct {
				Path: Good_Path.clone(),

				Kind: FormatKindEnum::Prettier,
			},
		])
		.expect("the snapshot is complete");

		fs::write(&Good_Path, b"damaged by an external formatter\n")
			.expect("the good fixture is damaged");

		fs::remove_dir_all(Blocked_Path.parent().expect("parent"))
			.expect("the blocked parent is removed before restore");

		let Failed = Fn(&Snapshot).expect_err("one snapshot cannot be restored");

		assert!(
			Failed.contains("Blocked"),
			"the failure names the path: {Failed}"
		);

		assert_eq!(
			fs::read(&Good_Path).expect("the good fixture is read"),
			b"original good\n".to_vec(),
			"the remaining snapshots are restored without stopping at the first failure"
		);

		let _ = fs::remove_dir_all(&Root);
	}
}
