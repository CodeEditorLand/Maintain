//! # Runtime::Command::Limit::Wait: wait for one child, killing it once the deadline passes

/// Wait for one child, killing it once the deadline passes; zero waits without
/// a deadline.
pub(super) fn Fn(
	Child:&mut std::process::Child,

	Program:&str,

	Seconds:u64,
) -> Type<i32> {

	if Seconds == 0 {
		return Ok(Child
			.wait()
			.map_err(|Cause| Enum::Command(format!("{}: {}", Program, Cause)))?
			.code()
			.unwrap_or(-1));
	}

	let Deadline =
		std::time::Instant::now() + std::time::Duration::from_secs(Seconds);

	loop {
		match Child.try_wait() {
			Ok(Some(Status)) => return Ok(Status.code().unwrap_or(-1)),

			Ok(None) => {},

			Err(Cause) => {
				return Err(Enum::Command(format!("{}: {}", Program, Cause)));
			},
		}

		if std::time::Instant::now() >= Deadline {
			let _ = Child.kill();

			let _ = Child.wait();

			return Err(Enum::Command(format!(
				"{}: timed out after {}s",

				Program, Seconds
			)));
		}

		std::thread::sleep(std::time::Duration::from_millis(25));
	}
}

use crate::Runtime::Error::{Enum, Result::Type};
