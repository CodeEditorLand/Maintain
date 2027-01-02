//! # Watch::Verb: the Rest live-watch verb the provider dispatches

/// The Rest `Watch --Live` verb, parsed by Rest's own parser so the compiler
/// defaults and the flag spellings stay owned by Rest.
///
/// # Errors
///
/// Returns the parser's message when the constructed command line is refused,
/// or when it does not parse to the Rest `Watch` verb.
pub fn Fn(
	Port: u16,

	Variant: &str,
) -> Result<Rest::CLI::Parser::Verb::ParserVerbEnum, String> {
	let Port = Port.to_string();

	let Args = Rest::CLI::Parser::Registry::Command::Fn(
		Rest::CLI::Parser::Registry::Watch::Const,
		&[
			(Rest::CLI::Parser::Registry::Live::Const.Name, None),
			(Rest::CLI::Parser::Registry::Port::Const.Name, Some(Port.as_str())),
			(Rest::CLI::Parser::Registry::Variant::Const.Name, Some(Variant)),
		],
	)?;

	let Parsed =
		<Rest::CLI::Parser::Root::ParserRootRow as clap::Parser>::try_parse_from(
			std::iter::once(String::from("Rest")).chain(Args),
		)
		.map_err(|Cause| Cause.to_string())?;

	match Parsed.Verb {
		Some(Verb @ Rest::CLI::Parser::Verb::ParserVerbEnum::Watch { .. }) => {
			Ok(Verb)
		},

		_ => {
			Err(String::from(
				"Rest Watch --Live did not parse to the Watch verb",
			))
		},
	}
}