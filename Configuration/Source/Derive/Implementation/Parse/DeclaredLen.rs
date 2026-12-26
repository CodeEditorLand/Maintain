//! # Derive::Implementation::Parse::DeclaredLen: Read the declared length of `pub const <Name>:[...; N]`.
//!
//! ## Contract
//!
//! - `Fn`: Read the declared length of `pub const <Name>:[...; N]`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Parse`; the parent module owns the
//!   shared contract.

/// Read the declared length of `pub const <Name>:[...; N]`.
pub(crate) fn Fn(Text:&str, Name:&str) -> usize {

	let Marker = format!("pub const {Name}:");

	let Some(At) = Text.find(&Marker) else {
		return 0;
	};

	let Rest = &Text[At + Marker.len()..];

	let Some(Open) = Rest.find('[') else {
		return 0;
	};

	let Rest = &Rest[Open..];

	let Some(Semi) = Rest.find(';') else {
		return 0;
	};

	{
		let Eliminated:String = (&Rest[Semi + 1..])
			.chars()
			.skip_while(|Each| Each.is_whitespace())
			.take_while(|Each| Each.is_ascii_digit())
			.collect();

		Eliminated
	}
	.parse()
	.unwrap_or(0)
}
