//! # Build::Driver::CLI::Producer::Close_Tree: close the Rest/Tree junction through the store or run the producer directly

/// Close `Need` through the store's junction when the store exists, or run the
/// Rest producer directly when it does not.
///
/// # Errors
///
/// Returns the junction or producer refusal as a message.
pub(crate) fn Fn(
	Knowledge: &std::path::Path,

	Need: &Store::Runtime::Poll::Need::PollNeed<'_>,

	Engine: &super::Rest_Producer::ProducerRest_Producer,
) -> Result<(), String> {
	match crate::Build::Driver::Export::Store::Absent::Fn(Knowledge) {
		true => {
			Store::Runtime::Junction::Producer::JunctionProducer::Produce(
				Engine, *Need, Knowledge,
			)
			.map_err(|Cause| format!("{Cause}"))
		},

		false => {
			Store::Runtime::Junction::Close::Fn(Knowledge, Need, Engine)
				.map(|_| ())
				.map_err(|Cause| format!("{Cause}"))
		},
	}
}
