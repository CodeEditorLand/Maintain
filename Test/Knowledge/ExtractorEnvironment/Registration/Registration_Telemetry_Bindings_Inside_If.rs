//! # Test::Knowledge::ExtractorEnvironment::Registration::Registration_Telemetry_Bindings_Inside_If: Derive::Registration::Extract Limits: it walks top-level expression

/// Derive::Registration::Extract Limits: it walks top-level expression
/// statements and function bodies but not `if`/`else` blocks. A synthetic
/// module with a `services.set` inside an `if` block shows the binding would be
/// read once the block is walked.
#[test]
#[ignore = "Derive::Registration::Extract Limits: if/else bindings are not walked"]
fn Fn() {
	let Text = concat!(
		"services.set(IFileService, fileService);\n",
		"if (supportsTelemetry()) {\n",
		"	services.set(IServerTelemetryService, telemetryService);\n",
		"}\n",
	);

	let Bindings = RegistrationExtract::Fn::Fn(Text, "Fixture.ts")
		.expect("the bindings are extracted");

	assert!(
		Bindings.iter().any(|Each| Each.Service == "IServerTelemetryService"),
		"the if-block binding would be read once if/else blocks are walked"
	);

	assert_eq!(Bindings.len(), 2, "both services.set calls become records");

	let Receipt = RegistrationExtract::Receipt::Fn(Text, "Fixture.ts")
		.expect("the pass is counted");

	assert_eq!(Receipt.Candidate, 2, "every services.set call is a candidate");

	assert_eq!(Receipt.Recognized, 2);

	assert_eq!(Receipt.Unsupported, 0);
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
