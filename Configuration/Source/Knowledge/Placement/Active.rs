//! # Knowledge::Placement::Active: whether a placement's regime matches the current environment

/// Whether a placement's regime matches the current environment.
///
/// Empty means every regime; `Key=Value` means the environment variable `Key`
/// must equal `Value`; a bare name means that environment variable must be set
/// and non-empty.
pub(in crate::Knowledge::Cycle::Placement) fn Fn(Regime:&str) -> bool {

	if Regime.is_empty() {
		return true;
	}

	match Regime.split_once('=') {
		Some((Key, Value)) => {
			Hosted::Environment::Read::String(Key)
				.map(|Each| Each == Value)
				.unwrap_or(false)
		},

		None => {
			Hosted::Environment::Read::String(Regime)
				.map(|Each| !Each.is_empty())
				.unwrap_or(false)
		},
	}
}
