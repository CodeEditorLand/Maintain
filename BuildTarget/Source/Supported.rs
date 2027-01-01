//! # BuildTarget::Supported: the one platform table (release coverage, host selection and triple detection)

/// One platform row: compile-time OS and architecture names, the Tauri Rust
/// target triple, the human-readable name and whether a release build covers
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {

	/// Compile-time operating system name (std::env::consts::OS spelling).
	pub OS: &'static str,

	/// Compile-time architecture name (std::env::consts::ARCH spelling).
	pub Arch: &'static str,

	/// The full Rust target triple (Tauri's contract).
	pub Triple: &'static str,

	/// The human-readable platform name.
	pub Name: &'static str,

	/// Whether a release build is supported on this platform.
	pub IsSupported: bool,
}

/// The one platform table: every platform a release covers plus the known
/// Linux arm64 triple the sidecar detector accepts. Every triple, name and
/// support flag is stated once here.
pub const Const: &[Row] = &[
	Row {

		OS: "macos",

		Arch: "aarch64",

		Triple: "aarch64-apple-darwin",

		Name: "macOS (Apple Silicon)",

		IsSupported: true,
	},

	Row {

		OS: "macos",

		Arch: "x86_64",

		Triple: "x86_64-apple-darwin",

		Name: "macOS (Intel)",

		IsSupported: true,
	},

	Row {

		OS: "linux",

		Arch: "x86_64",

		Triple: "x86_64-unknown-linux-gnu",

		Name: "Linux (x86_64)",

		IsSupported: true,
	},

	Row {

		OS: "windows",

		Arch: "x86_64",

		Triple: "x86_64-pc-windows-msvc",

		Name: "Windows (x86_64)",

		IsSupported: true,
	},

	Row {

		OS: "linux",

		Arch: "aarch64",

		Triple: "aarch64-unknown-linux-gnu",

		Name: "Linux (aarch64)",

		IsSupported: false,
	},
];

/// Finds one platform row by compile-time OS and architecture names.
pub fn Find(OS: &str, Arch: &str) -> Option<&'static Row> {

	Const.iter().find(|Each| Each.OS == OS && Each.Arch == Arch)
}

/// Every platform a release build supports.
pub fn Fn() -> Vec<crate::Architecture::BuildTargetArchitecture> {

	Const
		.iter()
		.filter(|Each| Each.IsSupported)
		.map(|Each| {
			crate::Architecture::BuildTargetArchitecture {
				Triple: Each.Triple.to_string(),
				Name: Each.Name.to_string(),
				IsSupported: Each.IsSupported,
			}
		})
		.collect()
}
