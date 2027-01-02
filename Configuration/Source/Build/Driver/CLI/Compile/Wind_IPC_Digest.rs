//! # Build::Driver::CLI::Compile::Wind_IPC_Digest: digest of Wind's compiled IPC tables: the Rest tree marker keys on it so a channel-registry change rebuilds the tree
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<String, String>`: FNV-1a 64-bit lowercase hex digest
//!   over the sorted forward-slashed relative paths and bytes of every file
//!   below `Element/Wind/Target/IPC` recursively (nested channel/event tables
//!   included).
//! - `MUST` propagate an unreadable directory, entry or file as `Err`, and
//!   refuse an absent or empty IPC output directory, so the Rest tree marker
//!   can never be keyed on a partial or missing IPC table set.

/// Digest of Wind's compiled IPC tables: the Rest tree marker keys on it so a
/// channel-registry change rebuilds the tree.
pub(crate) fn Fn(Root: &std::path::Path) -> Result<String, String> {
	let IPC = Root.join("Element/Wind/Target/IPC");

	let mut Paths: Vec<std::path::PathBuf> = Vec::new();

	super::Collect_Rewrite_Sources::Fn(&IPC, &mut Paths)?;

	if Paths.is_empty() {
		return Err(format!(
			"wind IPC output directory is empty: {}",
			IPC.display()
		));
	}

	let mut Entries: Vec<(String, std::path::PathBuf)> = Paths
		.into_iter()
		.map(|Path| -> Result<(String, std::path::PathBuf), String> {
			let Relative =
				Hosted::Path::Relative::Fn(&IPC, &Path).ok_or_else(|| {
					format!(
						"relative path {}: prefix not found",
						Path.display()
					)
				})?;

			Ok((Relative, Path))
		})
		.collect::<Result<Vec<(String, std::path::PathBuf)>, String>>()?;

	Entries.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Entries.dedup_by(|Left, Right| Left.0 == Right.0);

	let mut Stream = Hosted::Digest::Fnv64::Value::Fnv64ValueRow::New();

	Stream.Update(b"land.wind-ipc/1\n");

	for (Relative, Path) in Entries {
		let Length = std::fs::metadata(&Path)
			.map_err(|Why| format!("{}: {Why}", Path.display()))?
			.len();

		Stream.Update(Relative.as_bytes());

		Stream.Update(&[0u8]);

		Stream.Update(&Length.to_be_bytes());

		Hosted::Digest::Fnv64::Read_Into(&Path, &mut Stream)
			.map_err(|Why| format!("{}: {Why}", Path.display()))?;
	}

	Ok(Hosted::Digest::Fnv64::Format(Stream.Finish()))
}

use std::path::PathBuf;

use ::Runtime::Command::Stream;

use crate::{
	Build::Driver::CLI::{
		Compile::Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources,
		Resolve::Build::Fn as Build,
	},
	CLI::Build::Argument::BuildArgumentRow,
};
use self::Fn as Wind_IPC_Digest;
