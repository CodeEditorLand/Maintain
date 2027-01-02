//! # StateAuthority::Support::Source::DeriveConstant: derive one const expression from source

/// Derive `const <Symbol> = <Expression>;` from one source, or None.
pub(crate) fn Fn(Source: &str, Symbol: &str) -> Option<String> {
	let Marker = format!("const {Symbol}");

	let Start = Source.find(&Marker)?;

	let After = &Source[Start + Marker.len()..];

	let Eq = After.find('=')?;

	let Rest = &After[Eq + 1..];

	let End = Rest.find(';')?;

	Some(Rest[..End].trim().to_string())
}
