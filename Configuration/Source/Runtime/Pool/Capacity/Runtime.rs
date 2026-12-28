//! # Runtime::Pool::Capacity::Runtime: the tokio runtime, sized once
//!
//! ## Contract
//!
//! - `Fn() -> Option<&'static tokio::runtime::Runtime>` builds the runtime once
//!   through `Hosted::Execution::Runtime::Build` with `Limit::Fn()` workers and
//!   blocking cap and the canonical execution thread name; `None` keeps the
//!   caller's refusal path when the runtime cannot be built.
//!
//! ## Limits
//!
//! - The runtime is sized from `Limit::Fn()` (`MAINTAIN_WORKERS` else the
//!   machine) for both worker and blocking counts; all Tokio drivers are
//!   enabled by the shared builder.

/// The tokio runtime, sized once from `Limit`.
pub(in crate::Runtime::Pool) fn Fn() -> Option<&'static tokio::runtime::Runtime>
{

	static Tokio:OnceLock<Option<tokio::runtime::Runtime>> = OnceLock::new();

	Tokio
		.get_or_init(|| {
			let Workers = Limit::Fn();

			Hosted::Execution::Runtime::Build(
				Hosted::Execution::Topology::Tokio {
					WorkerThreads:Workers,

					MaxBlockingThreads:Workers,

					ThreadName:Hosted::Execution::Topology::THREAD_NAME,
				},
			)
			.ok()
		})
		.as_ref()
}

use std::sync::OnceLock;

use super::Limit;
