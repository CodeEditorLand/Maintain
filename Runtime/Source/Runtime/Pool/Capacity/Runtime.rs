//! # Runtime::Pool::Capacity::Runtime: the tokio runtime, sized once
//!
//! ## Contract
//!
//! - `Fn() -> Option<&'static tokio::runtime::Runtime>` builds the runtime once
//!   through `Hosted::Execution::Runtime::Build(Hosted::Execution::Topology::Topology::Maintain().Tokio)`
//!   with the memory-aware Maintain worker count, blocking cap and canonical
//!   execution thread name; `None` keeps the caller's refusal path when the
//!   runtime cannot be built.
//!
//! ## Limits
//!
//! - The runtime is sized from `Hosted::Execution::Topology::Topology::Maintain()`
//!   (`MAINTAIN_WORKERS` explicit override else memory-aware adaptive
//!   sizing) for both worker and blocking counts; all Tokio drivers are
//!   enabled by the shared builder.

/// The tokio runtime, sized once from the Hosted Maintain topology.
pub(in crate::Runtime::Pool) fn Fn() -> Option<&'static tokio::runtime::Runtime>
{
	static Tokio:OnceLock<Option<tokio::runtime::Runtime>> = OnceLock::new();

	Tokio
		.get_or_init(|| {
			Hosted::Execution::Runtime::Build(
				Hosted::Execution::Topology::Topology::Maintain().Tokio,
			)
			.ok()
		})
		.as_ref()
}

use std::sync::OnceLock;
