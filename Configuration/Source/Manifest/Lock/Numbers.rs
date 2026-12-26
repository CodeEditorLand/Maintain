//! # Manifest::Lock::Numbers: The first three numeric parts of a version, absent ones as zero.
//!
//! ## Contract
//!
//! - `Fn`: The first three numeric parts of a version, absent ones as zero.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Lock`; the parent module owns the shared contract.

/// The first three numeric parts of a version, absent ones as zero.
pub fn Fn(Version:&str) -> [u64; 3] {

	let mut Out = [0u64; 3];

	for (Index, Part) in Version.split(['.', '-', '+']).take(3).enumerate() {
		Out[Index] = Part.parse::<u64>().unwrap_or(0);
	}

	Out
}
