//! # Build::Driver::Substitute::Render::Ident: make a member name usable as a Rust identifier: drop a leading `*`, keep ASCII alphanumerics and `_`, map anything else to `_`

/// Make a member name usable as a Rust identifier: drop a leading `*`, keep
/// ASCII alphanumerics and `_`, map anything else to `_`.
pub(crate) fn Fn(Name: &str) -> String {
	let Trimmed = Name.trim_start_matches('*');

	let Clean: String = Trimmed
		.chars()
		.map(|Each| {
			match Each.is_ascii_alphanumeric() || Each == '_' {
				true => Each,

				false => '_',
			}
		})
		.collect();

	match Clean.is_empty() {
		true => String::from("member"),

		false => Clean,
	}
}

use self::Fn as Ident;
