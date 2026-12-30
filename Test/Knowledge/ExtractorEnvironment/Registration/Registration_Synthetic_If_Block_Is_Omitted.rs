//! # Test::Knowledge::ExtractorEnvironment::Registration::Registration_Synthetic_If_Block_Is_Omitted: A synthetic module shows the current registration pass: top-level and

/// A synthetic module shows the current registration pass: top-level and
/// function-body bindings are read, an `if`-block binding is omitted from both
/// records and candidates, and an unreadable implementation counts as
/// unsupported.
#[test]
fn Fn() {
	let Text = concat!(
		"services.set(IFileService, fileService);\n",
		"export function Setup() {\n",
		"	registerSingleton(ILoggerService, LoggerService, \
		 InstantiationType.Delayed);\n",
		"	if (supportsTelemetry()) {\n",
		"		services.set(IServerTelemetryService, telemetryService);\n",
		"	}\n",
		"}\n",
		"services.set(IUnreadable, makeService());\n",
	);

	let Bindings = RegistrationExtract::Fn::Fn(Text, "Fixture.ts")
		.expect("the fixture is extracted");

	assert_eq!(
		Bindings.len(),
		2,
		"the top-level and function-body bindings are read"
	);

	assert!(
		Bindings.iter().any(|Each| {
			Each.Service == "IFileService"
				&& Each.Kind == "Collection"
				&& Each.Lifecycle == "Instance"
		}),
		"a top-level services.set binding is a collection edge"
	);

	assert!(
		Bindings.iter().any(|Each| {
			Each.Service == "ILoggerService"
				&& Each.Kind == "Singleton"
				&& Each.Lifecycle == "Delayed"
		}),
		"a function-body registerSingleton keeps its lifecycle"
	);

	assert!(
		!Bindings.iter().any(|Each| Each.Service == "IServerTelemetryService"),
		"the if-block binding is omitted"
	);

	let Receipt = RegistrationExtract::Receipt::Fn(Text, "Fixture.ts")
		.expect("the fixture is counted");

	assert_eq!(
		Receipt.Candidate, 3,
		"every registration-shaped call is a candidate"
	);

	assert_eq!(Receipt.Recognized, 2, "two calls produce records");

	assert_eq!(
		Receipt.Unsupported, 1,
		"the unreadable implementation is unsupported"
	);
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::Extract as ChannelExtract, Stub::Extract as StubExtract};
use ::DeriveHandler::{Handler::Extract as HandlerExtract};
use ::DeriveSkyChannel::{SkyChannel::Extract as SkyChannelExtract};
use ::Derive::{Command::Extract as CommandExtract, Define::Extract as DefineExtract, Diff::Extract as DiffExtract, Registration::Extract as RegistrationExtract};
use ::DeriveDiscard::{Discard::Extract as DiscardExtract};
use ::DeriveRuntime::{Runtime::{Extract as RuntimeExtract, Resolve}};
use ::DeriveTrack::{Track::{Extract as TrackExtract, Project::Predicate}};
