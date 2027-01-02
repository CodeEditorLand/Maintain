//! # StateAuthority::Support::Registration::HasRegistration: whether a channel is registered with a handler

/// Whether `Source` registers `Channel` with `Handler`.
pub(crate) fn Fn(
	Registrations: &[(String, String, String)],

	Channel: &str,

	Handler: &str,
) -> bool {
	Registrations
		.iter()
		.any(|(_, Found, Name)| Found == Channel && Name == Handler)
}
