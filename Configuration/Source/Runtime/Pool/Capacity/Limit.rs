//! # Runtime::Pool::Capacity::Limit: the worker limit from the environment or the machine

/// The worker limit read from `MAINTAIN_WORKERS`, else the machine.
pub(in crate::Runtime::Pool) fn Fn() -> usize {

	match std::env::var("MAINTAIN_WORKERS") {
		Ok(Value) => {
			match Value.trim().parse::<usize>() {
				Ok(Count) => {
					match Count {
						0 => Machine::Fn(),

						_ => Count,
					}
				},

				Err(_) => Machine::Fn(),
			}
		},

		Err(_) => Machine::Fn(),
	}
}

use super::Machine;
