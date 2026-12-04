//=============================================================================//
// File Path: Element/Maintain/Source/Function/Manifest/Bare.rs
//=============================================================================//
// Module: Bare
//
// Brief Description: The plain version a requirement names.
//
// WHY THIS EXISTS:
// ================
//
// A manifest and a lock file spell the same version differently: the
// manifest says `^1.2.3` or `=1.2.3`, the lock says `1.2.3`. Comparing the
// two, or deciding whether a requirement has already moved, needs the one
// form they share. This module is that translation, and it is the only
// place the marker vocabulary is read.
//
// WHAT IT REFUSES:
// ================
//
// - A range: `>=1.2.3`, `1.2.x`, `*` and `latest` name no single version,
//   so the answer is none rather than the first number found.
// - A partial version: `1.2` is not a release, and treating it as one would
//   compare unequal things.
// - A guess: an unparseable string yields none, so a caller reports it
//   instead of writing something the manifest never meant.
//=============================================================================//

/// The plain version a requirement names, or none when it names a range.
pub fn Fn(Version:&str) -> Option<String> {
	let Trimmed = Version.trim();

	let Rest = match Trimmed.chars().next() {
		Some('=') | Some('~') | Some('^') => &Trimmed[1..],

		_ => Trimmed,
	};

	let Body = match Rest.strip_prefix('v') {
		Some(Stripped) => Stripped,
		None => Rest,
	};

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
			}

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
