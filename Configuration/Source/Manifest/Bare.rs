//! # Manifest::Bare: the plain version a requirement names
//!
//! ## Contract
//!
//! - `Fn(Version) -> Option<String>`: strip a leading `=`, `~`, `^` or `v` and
//!   return the plain version when it is `major.minor.patch` with an optional
//!   release tail.
//! - `MUST` return `None` for a range, a partial version or any string that is
//!   not three numeric parts.
//! - Refuses a range (`>=1.2.3`, `1.2.x`, `*`, `latest`): returns `None`
//!   (mechanism: `Numeric::Fn` match).
//!
//! ## Limits
//!
//! - Does not normalise the version or validate that the release tail is
//!   meaningful.
//! - Does not accept build metadata after `+`.
//!
//! Because: a manifest and a lock file spell the same version differently.
//!
//! Implementation detail: `Numeric::Fn`, `Digits::Fn` and `Release::Fn` are
//! used by `Fn` alone.

mod Numeric;

mod Digits;

mod Release;

/// The plain version a requirement names, or none when it names a range.
pub fn Fn(Version:&str) -> Option<String> {

	let Trimmed = Version.trim();

	let Rest = match Trimmed.chars().next() {
		Some('=') | Some('~') | Some('^') => &Trimmed[1..],

		_ => Trimmed,
	};

	let Body = M!(Take_Some_Or(Rest.strip_prefix('v'), Stripped, Rest));

	match crate::Manifest::Bare::Numeric::Fn(Body) {
		true => Some(Body.to_string()),

		false => None,
	}
}
