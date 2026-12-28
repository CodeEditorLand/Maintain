//! # Runtime::Pool::Capacity::Machine: how many cores the machine reports

/// How many cores the machine reports.
pub(in crate::Runtime::Pool) fn Fn() -> usize {

	match std::thread::available_parallelism() {
		Ok(Count) => Count.get(),

		Err(_) => 1,
	}
}
