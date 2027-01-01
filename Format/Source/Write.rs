//! # Format::Write: write through the shared transient-lock retry helper
//!
//! ## Contract
//!
//! - `Fn(Path, Bytes)` delegates to `Hosted::Platform::Retry_Lock::Write`,
//!   which writes the complete bytes and returns the final I/O error if the
//!   file cannot be written.
//! - Transient sharing/mapping errors (Windows `1224`, `32`, `5`; Unix `EBUSY`,
//!   `ETXTBSY`; `Interrupted`/`WouldBlock` on any target) are retried with
//!   bounded backoff so a formatter or indexer that briefly maps a source file
//!   cannot abort the whole Format run.
//! - Every other I/O error, and the final retry failure, is returned unchanged.
//!
//! ## Limits
//!
//! - Retries are bounded by the shared `Retry_Lock::Policy` default (13 total
//!   attempts, 25–200 ms backoff); a permanently mapped file still returns its
//!   original error. Retry policy and classification live in
//!   `Hosted::Platform::Retry_Lock`, not here.

/// Write `Bytes` to `Path`, retrying transient filesystem locks.
pub fn Fn(Path: &std::path::Path, Bytes: &[u8]) -> std::io::Result<()> {

	Hosted::Platform::Retry_Lock::Write(Path, Bytes)
}
