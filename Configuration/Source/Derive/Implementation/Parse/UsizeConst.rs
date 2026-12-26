//! # Derive::Implementation::Parse::UsizeConst: Read a `pub const <Name>:usize = <N>usize;` count.
//!
//! ## Contract
//!
//! - `Fn`: Read a `pub const <Name>:usize = <N>usize;` count.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Parse`; the parent module owns the
//!   shared contract.

/// Read a `pub const <Name>:usize = <N>usize;` count.
pub(crate) fn Fn(Text:&str, Name:&str) -> usize {

	let Marker = format!("pub const {Name}:usize = ");

	let Some(At) = Text.find(&Marker) else {
		return 0;
	};

	{
		let Eliminated:String = (&Text[At + Marker.len()..])
			.chars()
			.take_while(|Each| Each.is_ascii_digit())
			.collect();

		Eliminated
	}
	.parse()
	.unwrap_or(0)
}
