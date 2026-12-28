//! # Runtime::Pool::Capacity::Rayon: the rayon pool, sized once
//!
//! ## Contract
//!
//! - `Fn() -> Option<&'static rayon::ThreadPool>` builds the pool once through
//!   `Hosted::Execution::Rayon::Build(Limit::Fn(), Stack::Const)`, so the one
//!   execution owner constructs every Rayon pool; `None` keeps the caller's
//!   sequential fallback when the pool cannot be built.
//!
//! ## Limits
//!
//! - The pool is sized from `Limit::Fn()` (`MAINTAIN_WORKERS` else the machine)
//!   and every worker gets `Stack::Const` (64 MiB).

/// The rayon pool, sized once from `Limit`.
pub(in crate::Runtime::Pool) fn Fn() -> Option<&'static rayon::ThreadPool> {

	static Threads:OnceLock<Option<rayon::ThreadPool>> = OnceLock::new();

	Threads
		.get_or_init(|| {
			Hosted::Execution::Rayon::Build(Limit::Fn(), Stack::Const).ok()
		})
		.as_ref()
}

use std::sync::OnceLock;

use super::{Limit, Stack};
