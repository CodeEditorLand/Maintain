//! # BuildTarget::Detect: the Tauri triple of this machine

/// The Tauri target triple of the machine running this build, read from the
/// one platform table (`Hosted::Platform::Target::Find` by the compile-time OS
/// and architecture); an unknown pair is refused naming both halves.
pub fn Fn() -> Result<String, String> {
	let OS = std::env::consts::OS;

	let Arch = std::env::consts::ARCH;

	match Hosted::Platform::Target::Find(OS, Arch) {
		Some(Row) => Ok(Row.Triple.to_string()),

		None => Err(format!("Unsupported OS-Arch for sidecar: {OS}-{Arch}")),
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn test_known_platforms() {
		let Triple = Fn().expect("supported platform");

		let Valid = |Character: char| {
			Character.is_alphanumeric() || Character == '-' || Character == '_'
		};

		assert!(Triple.chars().all(Valid));

		assert!(Triple.matches('-').count() >= 2);
	}
}
