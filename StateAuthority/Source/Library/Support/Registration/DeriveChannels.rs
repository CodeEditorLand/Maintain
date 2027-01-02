//! # StateAuthority::Support::Registration::DeriveChannels: derive channel tokens in source order

/// Derive channel tokens in source order.
pub(crate) fn Fn(Registrations: &[(String, String, String)]) -> Vec<String> {
	Registrations.iter().map(|(Token, ..)| Token.clone()).collect()
}
