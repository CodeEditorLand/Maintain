//! # Derive::Implementation::Parse::UsizeConst: Read a `pub const <Name>: usize = <N>usize;` count.
//!
//! ## Contract
//!
//! - `Fn`: Read a `pub const <Name>: usize = <N>usize;` count, with or without
//!   whitespace around the type and `=`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Parse`; the parent module owns the
//!   shared contract.

/// Read a `pub const <Name>: usize = <N>usize;` count.
pub(crate) fn Fn(Text:&str, Name:&str) -> usize {

	let Marker = format!("pub const {Name}:");

	let Some(At) = Text.find(&Marker) else {
		return 0;
	};

	let Rest = Text[At + Marker.len()..].trim_start();

	let Some(Rest) = Rest.strip_prefix("usize") else {
		return 0;
	};

	let Some(Rest) = Rest.trim_start().strip_prefix('=') else {
		return 0;
	};

	{
		let Eliminated:String = Rest
			.trim_start()
			.chars()
			.take_while(|Each| Each.is_ascii_digit())
			.collect();

		Eliminated
	}
	.parse()
	.unwrap_or(0)
}
