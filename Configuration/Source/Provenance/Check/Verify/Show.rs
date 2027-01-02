//! # Provenance::Check::Verify::Show: show one recorded SHA-256 digest or a dash

/// Show one recorded SHA-256 digest, or `-` when it is empty.
pub(super) fn Fn(SHA: &str) -> &str {
	match SHA.is_empty() {
		true => "-",

		false => SHA,
	}
}
