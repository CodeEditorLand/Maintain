//! # Knowledge::Pages::Retry: retry a store operation that fails only on the lock

/// Retry a store operation that fails only because another process holds the
/// store lock, with bounded exponential backoff.
pub(in crate::Knowledge::Cycle::Pages) fn Fn<T>(
	Op:impl Fn() -> Result<T, String>,
) -> Result<T, String> {

	Tabular::Storage::Open::Lock::Retry::Fn(Op)
}
