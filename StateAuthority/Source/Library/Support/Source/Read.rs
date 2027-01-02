//! # StateAuthority::Support::Source::Read: read one repository-relative source, retrying transient Windows locks

/// Read one repository-relative source, retrying transient Windows locks.
pub(crate) fn Fn(Root: &std::path::Path, Relative: &str) -> Result<String, String> {
	let At = Root.join(Relative);

	for Attempt in 0..5 {
		match std::fs::read_to_string(&At) {
			Ok(Text) => return Ok(Text),

			Err(Cause) => {
				if matches!(Cause.raw_os_error(), Some(32) | Some(33))
					&& Attempt < 4
				{
					std::thread::sleep(std::time::Duration::from_millis(100));

					continue;
				}

				return Err(format!(
					"state-authority: {}: {Cause}",
					At.display()
				));
			},
		}
	}

	Err(format!("state-authority: source stayed locked {}", At.display()))
}
