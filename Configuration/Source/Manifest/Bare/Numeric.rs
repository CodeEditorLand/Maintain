//! # Manifest::Bare::Numeric: Whether `Text` is `major.minor.patch` with an optional release tail.
//!
//! ## Contract
//!
//! - `Fn`: Whether `Text` is `major.minor.patch` with an optional release tail.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Bare`; the parent module owns the shared contract.

/// Whether `Text` is `major.minor.patch` with an optional release tail.
pub fn Fn(Text:&str) -> bool {

	let (Core, Tail) = match Text.split_once('-') {
		Some((Core, Tail)) => (Core, Some(Tail)),

		None => (Text, None),
	};

	let mut Parts = Core.split('.');

	for _ in 0..3 {
		match Parts.next() {
			Some(Part) => {
				if !crate::Manifest::Bare::Digits::Fn(Part) {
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
		Some(Tail) => {
			!Tail.is_empty()

				&& Tail.chars().all(crate::Manifest::Bare::Release::Fn)
		},

		None => true,
	}
}
