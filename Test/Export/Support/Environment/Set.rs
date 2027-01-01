//! # Test::Export::Support::Environment::Set: Set `Key` to `Value` and remember what to restore.

impl super::SupportEnvironment {
	/// Set `Key` to `Value` and remember what to restore.
	pub(crate) fn Set(Key: &str, Value: &str) -> Self {
		let Previous = std::env::var_os(Key);

		unsafe {
			std::env::set_var(Key, Value);
		}

		Self { Key: Key.to_string(), Previous }
	}
}
