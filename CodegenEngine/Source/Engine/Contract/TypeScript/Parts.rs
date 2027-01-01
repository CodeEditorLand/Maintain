//! # CodegenEngine::Engine::Contract::TypeScript::Parts: split an operation identity
//!
//! ## Contract
//!
//! - `Fn(Identity:&str) -> Result<(&str, &str), Vec<String>>`: the channel and
//!   method an operation identity names.
//! - Refuses an identity that is not `VSCode.<channel>.<method>` (mechanism:
//!   `Result<_, Vec<String>>`).
//!
//! ## Limits
//!
//! - Returns the first refusal only.

/// The channel and method an operation identity names.
pub fn Fn(Identity:&str) -> Result<(&str, &str), Vec<String>> {

	let (Prefix, Method) = M!(Take_Some_Or(Identity.rsplit_once('.'), Each, {
		return Err(vec![format!(
			"identity `{Identity}` has no `<channel>.<method>` shape"
		)]);
	}));

	let (Namespace, Channel) =
		M!(Take_Some_Or(Prefix.rsplit_once('.'), Each, {
			return Err(vec![format!(
				"identity `{Identity}` has no namespace before the channel"
			)]);
		}));

	match Namespace {
		"VSCode" => Ok((Channel, Method)),

		_ => {
			Err(vec![format!(
				"identity `{Identity}` is not a `VSCode` operation"
			)])
		},
	}
}
