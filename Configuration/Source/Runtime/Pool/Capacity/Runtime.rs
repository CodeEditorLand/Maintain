//! # Runtime::Pool::Capacity::Runtime: the tokio runtime, sized once

/// The tokio runtime, sized once from `Limit`.
pub(in crate::Runtime::Pool) fn Fn() -> Option<&'static tokio::runtime::Runtime>
{

	static Tokio:OnceLock<Option<tokio::runtime::Runtime>> = OnceLock::new();

	Tokio
		.get_or_init(|| {
			tokio::runtime::Builder::new_multi_thread()
				.worker_threads(Limit::Fn())
				.max_blocking_threads(Limit::Fn())
				.enable_all()
				.build()
				.ok()
		})
		.as_ref()
}

use std::sync::OnceLock;

use super::Limit;
