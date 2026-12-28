//! # Test::Export::Support::Environment::Unset: Unset `Key` and remember what to restore.

impl super::Struct {

	/// Unset `Key` and remember what to restore.
	pub(crate) fn Unset(Key:&str) -> Self {
		let Previous = std::env::var_os(Key);

		unsafe {
			std::env::remove_var(Key);
		}

		Self { Key:Key.to_string(), Previous }
	}
}
