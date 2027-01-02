//! # Build::Driver::CLI::Producer::Rest_Producer::ImplProducer: the Rest server junction producer

impl Store::Runtime::Junction::Producer::JunctionProducer
	for ProducerRest_Producer
{
	fn Produce(
		&self,

		_Need: Store::Runtime::Poll::Need::PollNeed<'_>,

		_Store: &std::path::Path,
	) -> Result<(), String> {
		let Pairs: Vec<(&str, &str)> = self
			.Environment
			.iter()
			.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
			.collect();

		let Code = Stream::Fn(
			&self.Program,
			&[Rest::CLI::Parser::Registry::Server::Const],
			&self.Directory,
			&Pairs,
		)
		.map_err(|Cause| format!("Rest server could not run: {Cause}"))?;

		match Code == 0 {
			true => Ok(()),

			false => {
				Err(format!(
					"Rest server exited {Code}: the tree Sky consumes was not \
					 rebuilt"
				))
			},
		}
	}
}

use std::path::Path;

use ::Runtime::Command::Stream;

use super::ProducerRest_Producer;