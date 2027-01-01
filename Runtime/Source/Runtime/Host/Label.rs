//! # Runtime::Host::Label: the portable host directory label for the current target
//!
//! ## Contract
//!
//! - `Fn() -> String`: the portable host directory name for the compile target;
//!   unknown pairs fall back to `<os>-<arch>`.
//!
//! ## Limits
//!
//! - Reads only the compile-time target constants; never probes the host.

/// The portable host directory label for the current host.
pub fn Fn() -> String {

	(match (::Hosted::Platform::OS::Const, ::Hosted::Platform::Arch::Const) {
		("windows", "x86_64") => "win-x64",

		("windows", "aarch64") => "win-arm64",

		("linux", "x86_64") => "linux-x64",

		("linux", "aarch64") => "linux-arm64",

		("macos", "aarch64") => "mac-arm64",

		("macos", "x86_64") => "mac-x64",

		(OS, Architecture) => {
			return format!("{OS}-{Architecture}");
		},
	})
	.to_string()
}
