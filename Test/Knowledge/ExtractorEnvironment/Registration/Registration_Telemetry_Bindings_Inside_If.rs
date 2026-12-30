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

use ::DeriveChannel::{Channel::Extract as ChannelExtract, Stub::Extract as StubExtract};
use ::DeriveHandler::{Handler::Extract as HandlerExtract};
use ::DeriveSkyChannel::{SkyChannel::Extract as SkyChannelExtract};
use ::Derive::{Command::Extract as CommandExtract, Define::Extract as DefineExtract, Diff::Extract as DiffExtract, Registration::Extract as RegistrationExtract};
use ::DeriveDiscard::{Discard::Extract as DiscardExtract};
use ::DeriveRuntime::{Runtime::{Extract as RuntimeExtract, Resolve}};
use ::DeriveTrack::{Track::{Extract as TrackExtract, Project::Predicate}};
