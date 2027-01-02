//! # BuildTarget::Current: the platform this binary was built for
//!
//! ## Contract
//!
//! - `Fn() -> crate::Architecture::BuildTargetArchitecture`: the platform this
//!   binary was compiled for, selected from the one platform table
//!   (`Hosted::Platform::Target::Find` by the compile-time OS and
//!   architecture); an unsupported or unknown pair reports `unknown` and
//!   `false`.

/// The platform this binary was compiled for, selected from the one platform
/// table (`Hosted::Platform::Target::Find` by the compile-time OS and
/// architecture); an unsupported or unknown pair reports `unknown` and
/// `false`.
pub fn Fn() -> crate::Architecture::BuildTargetArchitecture {
	match Hosted::Platform::Target::Find(std::env::consts::OS, std::env::consts::ARCH) {
		Some(Row) if Row.IsSupported => {
			crate::Architecture::BuildTargetArchitecture {
				Triple: Row.Triple.to_string(),

				Name: Row.Name.to_string(),

				IsSupported: true,
			}
		},

		_ => {
			crate::Architecture::BuildTargetArchitecture {
				Triple: "unknown".to_string(),

				Name: "Unknown".to_string(),

				IsSupported: false,
			}
		},
	}
}
