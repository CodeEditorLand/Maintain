//! # BuildTarget::Current: the platform this binary was built for

/// The platform this binary was compiled for, selected from the one platform
/// table (`Supported::Find` by the compile-time OS and architecture); an
/// unsupported or unknown pair reports `unknown` and `false`.
pub fn Fn() -> crate::Architecture::BuildTargetArchitecture {

	match crate::Supported::Find(std::env::consts::OS, std::env::consts::ARCH) {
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
