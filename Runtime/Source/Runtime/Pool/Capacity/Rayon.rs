//! # Runtime::Pool::Capacity::Rayon: the rayon pool, sized once
//!
//! ## Contract
//!
//! - `Fn() -> Option<&'static rayon::ThreadPool>` builds the pool once through
//!   `Hosted::Execution::Rayon::Build_With(Hosted::Execution::Topology::Topology::Maintain().Rayon)`, so
//!   the one execution owner constructs every Rayon pool from the memory-aware
//!   Maintain topology; `None` keeps the caller's sequential fallback when
//!   the pool cannot be built.
//!
//! ## Limits
//!
//! - The pool is sized from `Hosted::Execution::Topology::Topology::Maintain()`
//!   (`MAINTAIN_WORKERS` explicit override else memory-aware adaptive
//!   sizing) and every worker gets the shared 64 MiB Rayon stack.

/// The rayon pool, sized once from the Hosted Maintain topology.
pub(in crate::Runtime::Pool) fn Fn() -> Option<&'static rayon::ThreadPool> {
	static Threads:OnceLock<Option<rayon::ThreadPool>> = OnceLock::new();

	Threads
		.get_or_init(|| {
			Hosted::Execution::Rayon::Build_With(
				Hosted::Execution::Topology::Topology::Maintain().Rayon,
			)
			.ok()
		})
		.as_ref()
}

use std::sync::OnceLock;
