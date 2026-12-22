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
//!   (mechanism: `Numeric` match).
//!
//! ## Limits
//!
//! - Does not normalise the version or validate that the release tail is
//!   meaningful.
//! - Does not accept build metadata after `+`.
//!
//! Because: a manifest and a lock file spell the same version differently.
//!
//! Implementation detail: `Numeric`, `Digits` and `Release` are used by `Fn`
//! alone.

/// The plain version a requirement names, or none when it names a range.
pub fn Fn(Version:&str) -> Option<String> {

	let Trimmed = Version.trim();

	let Rest = match Trimmed.chars().next() {
		Some('=') | Some('~') | Some('^') => &Trimmed[1..],

		_ => Trimmed,
	};

	let Body = M!(Take_Some_Or(Rest.strip_prefix('v'), Stripped, Rest));

	match Numeric(Body) {
		true => Some(Body.to_string()),

		false => None,
	}
}

/// Whether `Text` is `major.minor.patch` with an optional release tail.
fn Numeric(Text:&str) -> bool {

	let (Core, Tail) = match Text.split_once('-') {
		Some((Core, Tail)) => (Core, Some(Tail)),

		None => (Text, None),
	};

	let mut Parts = Core.split('.');

	for _ in 0..3 {
		match Parts.next() {
			Some(Part) => {
				if !Digits(Part) {
					return false;
				}
			},

			None => return false,
		}
	}

	if Parts.next().is_some() {
		return false;
	}

	match Tail {
		Some(Tail) => !Tail.is_empty() && Tail.chars().all(Release),

		None => true,
	}
}

/// Whether `Part` is one or more decimal digits.
fn Digits(Part:&str) -> bool {

	!Part.is_empty() && Part.chars().all(|Each| Each.is_ascii_digit())
}

/// Whether one character of a release tail is allowed to appear in it.
fn Release(Each:char) -> bool {

	Each.is_ascii_alphanumeric() || Each == '.' || Each == '-'
}
