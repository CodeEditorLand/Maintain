//! # Build::Driver::Export::Store::Retry: retry a store operation that fails only because another process holds the store lock, with bounded backoff

/// Retry a store operation that fails only because another process holds the
/// store lock, with bounded backoff.
pub(crate) fn Fn<T>(Op: impl Fn() -> Result<T, String>) -> Result<T, String> {
	Tabular::Storage::Open::Lock::Retry::Fn(Op)
}

use crate::Build::Driver::Export::Hook::Build::Fn as Build;
use self::Fn as Retry;
