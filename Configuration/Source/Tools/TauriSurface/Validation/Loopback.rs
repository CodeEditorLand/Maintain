//! # Tools::TauriSurface::Validation::Loopback: whether `URL` is a loopback http(s) pattern.
//!
//! ## Contract
//!
//! - `Fn`: Whether `URL` is a loopback http(s) pattern.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Whether `URL` is a loopback http(s) pattern.
pub(in crate::Tools::TauriSurface) fn Fn(URL: &str) -> bool {
	let Pattern = Hosted::Regex::Compile::Fn(
		r"^(https?)://([^/:]+)(?::(?:\*|\d+))?(?:/.*)?$",
	)
	.expect("loopback regex is valid");

	match Pattern.captures(URL) {
		Some(Capture) => LOOPBACK_HOSTS.contains(&&Capture[2]),

		None => false,
	}
}

use crate::Tools::TauriSurface::Constant::Scan::LoopbackHosts::Const as LOOPBACK_HOSTS;
