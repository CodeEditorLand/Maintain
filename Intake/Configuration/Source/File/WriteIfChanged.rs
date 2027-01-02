//! # Intake::File::WriteIfChanged: write bytes unless the file already holds them
//!
//! ## Contract
//!
//! - `Fn(Path:&Path, Bytes:&[u8]) -> Result<()>`: atomically write bytes unless
//!   the file already holds them, through `Hosted::File::Writes::WriteChangedBytes::Fn`
//!   (byte compare, parent directories, unique sibling temporary + rename).
//!
//! ## Limits
//!
//! - One leaf of `Intake::File`; the parent module owns the shared contract.

/// Write these bytes to `Path`, unless it already holds them.
///
/// The write is staged beside the destination and renamed into place, so a
/// reader never observes a partial file. Only `OUT_DIR` is written here.
///
/// # Errors
///
/// Returns `Err` when the existing file cannot be read, the staged file
/// cannot be created or written, or the rename fails.
pub fn Fn(Path: &Path, Bytes: &[u8]) -> Result<()> {
	Hosted::File::Writes::WriteChangedBytes::Fn(Path, Bytes).map(|_| ())
}

use std::path::Path;

use crate::Contract::Result::ContractResultType as Result;
