//! # Runtime::Pool::Capacity::Rayon: the rayon pool, sized once

use std::sync::OnceLock;

use super::{Limit, Stack};

/// The rayon pool, sized once from `Limit`.
pub(in crate::Runtime::Pool) fn Fn() -> Option<&'static rayon::ThreadPool> {
	static Threads:OnceLock<Option<rayon::ThreadPool>> = OnceLock::new();

	Threads
		.get_or_init(|| {
			rayon::ThreadPoolBuilder::new()
				.num_threads(Limit::Fn())
				.stack_size(Stack::Const)
				.build()
				.ok()
		})
		.as_ref()
}
