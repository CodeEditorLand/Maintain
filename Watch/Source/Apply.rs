//! # Watch::Apply: publish the live provider environment to this process

/// Publish every pair to this process's environment.
///
/// Call only from the CLI bootstrap before the watcher runtime starts; no
/// other thread may read or write the environment concurrently.
pub fn Fn(Pairs: &[(String, String)]) {

	for (Key, Value) in Pairs {
		// SAFETY: the provider calls this once from the `cli-main` worker
		// before it builds the Tokio runtime; the process main thread is
		// blocked joining that worker and never touches the environment, and
		// the watcher reads these values only after the runtime starts.
		unsafe {
			std::env::set_var(Key, Value);
		}
	}
}
