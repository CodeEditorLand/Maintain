//! # Intake::File::WriteIfChanged: write bytes unless the file already holds them
//!
//! ## Contract
//!
//! - `Fn(Path:&Path, Bytes:&[u8]) -> Result<()>`: atomically write bytes unless
//!   the file already holds them.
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
pub fn Fn(Path:&Path, Bytes:&[u8]) -> Result<()> {
	match fs::read(Path) {
		Ok(Old) => {
			match Old == Bytes {
				true => {
					return Ok(());
				},

				false => {},
			}
		},

		Err(Cause) => {
			match Cause.kind() {
				std::io::ErrorKind::NotFound => {},

				_ => {
					return Err(Cause.to_string());
				},
			}
		},
	}

	static Serial:std::sync::atomic::AtomicU64 =
		std::sync::atomic::AtomicU64::new(0);

	let (Stage, mut File) = loop {
		let Candidate = Path.with_extension(format!(
			"stage-{}-{}",
			std::process::id(),
			Serial.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
		));

		match fs::OpenOptions::new()
			.write(true)
			.create_new(true)
			.open(&Candidate)
		{
			Ok(It) => {
				break (Candidate, It);
			},

			Err(Cause) => {
				match Cause.kind() {
					std::io::ErrorKind::AlreadyExists => {
						continue;
					},

					_ => {
						return Err(Cause.to_string());
					},
				}
			},
		}
	};

	let Written = File.write_all(Bytes);

	drop(File);

	let Result = Written.and_then(|_| fs::rename(&Stage, Path));

	match Result.is_err() {
		true => {
			let _ = fs::remove_file(&Stage);
		},

		false => {},
	}

	Result.map_err(|Cause| Cause.to_string())
}

use std::fs;
use std::io::Write;
use std::path::Path;

use crate::Contract::Result::Type as Result;
