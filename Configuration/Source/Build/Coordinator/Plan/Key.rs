//! # Build::Coordinator::Plan::Key: stable fingerprint of the plan ordered stages

impl super::Struct {
	/// Stable fingerprint of the plan's ordered stages; identical plans share
	/// one live run through single-flight.
	pub fn Key(&self) -> String {
		{
			let Eliminated: Vec<String> = self
				.Stages
				.iter()
				.map(|Each| {
					format!(
						"{}:{}:{:?}",
						Each.Kind.As_Str(),
						Each.Name,
						Each.Timeout
					)
				})
				.collect();

			Eliminated
		}
		.join("|")
	}
}
