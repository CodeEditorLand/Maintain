//! # Watch::Verb: the Rest live-watch verb the provider dispatches

/// The Rest `Watch --Live` verb, parsed by Rest's own parser so the compiler
/// defaults and the flag spellings stay owned by Rest.
///
/// # Errors
///
/// Returns the parser's message when the constructed command line is refused,
/// or when it does not parse to the Rest `Watch` verb.
pub fn Fn(
	Port:u16,

	Variant:&str,
) -> Result<Rest::CLI::Parser::Verb::Enum, String> {

	let Port = Port.to_string();

	let Parsed =
		<Rest::CLI::Parser::Root::Struct as clap::Parser>::try_parse_from([
			String::from("Rest"),

			String::from(Rest::CLI::Parser::Registry::Watch),

			format!("--{}", Rest::CLI::Parser::Registry::Live.Name),

			format!("--{}", Rest::CLI::Parser::Registry::Port.Name),

			Port,

			format!("--{}", Rest::CLI::Parser::Registry::Variant.Name),

			Variant.to_string(),
		])
		.map_err(|Cause| Cause.to_string())?;

	match Parsed.Verb {
		Some(Verb @ Rest::CLI::Parser::Verb::Enum::Watch { .. }) => Ok(Verb),

		_ => {
			Err(String::from(
				"Rest Watch --Live did not parse to the Watch verb",
			))
		},
	}
}
