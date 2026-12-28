//! # Runtime::Pool::Capacity::Limit: the worker limit from the environment or the machine

/// The worker limit read from `MAINTAIN_WORKERS`, else the machine.
pub(in crate::Runtime::Pool) fn Fn() -> usize {

	match Hosted::Environment::Read::String("MAINTAIN_WORKERS") {
		Some(Value) => {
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

		None => Machine::Fn(),
	}
}

use super::Machine;
