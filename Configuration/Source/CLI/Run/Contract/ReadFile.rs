//! # CLI::Run::Contract::ReadFile: read one UTF-8 text file
//!
//! ## Contract
//!
//! - `Fn(Path:&std::path::Path) -> Result<String,
//!   Generator::Runtime::Error::Enum>`: read a UTF-8 text file, mapping the IO
//!   failure into the runtime error.

/// Read a UTF-8 text file, mapping the IO failure into the runtime error.
pub(in crate::CLI::Run) fn Fn(
	Path: &std::path::Path,
) -> Result<String, ::Generator::Runtime::Error::RuntimeErrorEnum> {
	std::fs::read_to_string(Path)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::IO)
}
