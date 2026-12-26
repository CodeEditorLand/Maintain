//! # Format::Write: retry transient Windows file-mapping locks on writes
//!
//! ## Contract
//!
//! - `Fn(Path, Bytes)` writes the complete bytes and returns the final I/O
//!   error if the file cannot be written.
//! - On Windows, transient sharing/mapping errors (`1224`, `32`, `5`) are
//!   retried with bounded backoff so a formatter or indexer that briefly maps
//!   a source file cannot abort the whole Format run.
//! - Every other I/O error, and the final retry failure, is returned unchanged.
//!
//! ## Limits
//!
//! - Retries are bounded (12 attempts, 25–200 ms backoff) and only apply on
//!   Windows; a permanently mapped file still returns its original error.

/// Write `Bytes` to `Path`, retrying transient Windows mapping locks.
pub fn Fn(Path:&std::path::Path, Bytes:&[u8]) -> std::io::Result<()> {

	#[cfg(windows)]
	{
		let mut Attempt = 0u32;

		loop {
			match std::fs::write(Path, Bytes) {
				Ok(()) => return Ok(()),

				Err(Error)

					if matches!(Error.raw_os_error(), Some(1224 | 32 | 5))

						&& Attempt < 12 =>
				{
					Attempt += 1;

					std::thread::sleep(std::time::Duration::from_millis(
						25 * u64::from(Attempt.min(8)),
					));
				},

				Err(Error) => return Err(Error),
			}
		}
	}

	#[cfg(not(windows))]
	{
		std::fs::write(Path, Bytes)
	}
}
