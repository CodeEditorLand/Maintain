//! # Knowledge::Pages::Locked: whether a store error is the redb file-lock refusal

/// Whether a store error is the redb file-lock refusal.
pub(in crate::Knowledge::Cycle::Pages) fn Fn(Cause:&str) -> bool {

	Tabular::Storage::Open::Lock::Locked::Fn(Cause)
}
