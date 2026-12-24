//! # Test::GenerationEffect::Support::Write_At: A `Write` effect for `Bytes` at `At` under the `Test` producer.

use Store::Build::Generation::Effect;

/// A `Write` effect for `Bytes` at `At` under the `Test` producer.
pub(crate) fn Fn(At:&std::path::Path, Bytes:&[u8]) -> Effect::Enum {
	Effect::Enum::Write {
		Path:At.display().to_string(),

		Bytes:Bytes.to_vec(),

		Producer:String::from("Test"),
	}
}
