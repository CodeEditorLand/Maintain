//! # Runtime::Command::Limit::Drain: read one captured stream to its end

/// Read one captured stream to its end, ignoring read errors.
pub(super) fn Fn<T:std::io::Read>(Stream:Option<T>) -> String {

	let mut Buffer = String::new();

	match Stream {
		Some(mut Each) => {
			let _ = Each.read_to_string(&mut Buffer);
		},

		None => {},
	}

	Buffer
}
