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
use Derive::Channel::Extract as ChannelExtract;
use Derive::Command::Extract as CommandExtract;
use Derive::Define::Extract as DefineExtract;
use Derive::Diff::Extract as DiffExtract;
use Derive::Discard::Extract as DiscardExtract;
use Derive::Handler::Extract as HandlerExtract;
use Derive::Registration::Extract as RegistrationExtract;
use LibraryMaintain::Derive::Runtime::Extract as RuntimeExtract;
use LibraryMaintain::Derive::Runtime::Resolve;
use Derive::SkyChannel::Extract as SkyChannelExtract;
use Derive::Stub::Extract as StubExtract;
use LibraryMaintain::Derive::Track::Extract as TrackExtract;
use LibraryMaintain::Derive::Track::Project::Predicate;
