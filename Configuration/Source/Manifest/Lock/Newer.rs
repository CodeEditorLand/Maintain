//! # Manifest::Lock::Newer: Whether `Left` names a higher release than `Right`.
//!
//! ## Contract
//!
//! - `Fn`: Whether `Left` names a higher release than `Right`.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Lock`; the parent module owns the shared contract.

/// Whether `Left` names a higher release than `Right`.
pub fn Fn(Left:&str, Right:&str) -> bool {

	let A = crate::Manifest::Lock::Numbers::Fn(Left);

	let B = crate::Manifest::Lock::Numbers::Fn(Right);

	for Index in 0..3 {
		if A[Index] != B[Index] {
			return A[Index] > B[Index];
		}
	}

	false
}
