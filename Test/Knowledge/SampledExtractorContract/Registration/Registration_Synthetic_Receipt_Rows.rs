//! # Test::Knowledge::SampledExtractorContract::Registration::Registration_Synthetic_Receipt_Rows: A synthetic registration module shows exact rows and receipt counts:

/// A synthetic registration module shows exact rows and receipt counts:
/// top-level and function-body bindings are recognized, an `if`-block binding
/// is omitted from both, and an unreadable implementation is a candidate with
/// no record.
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

	let Records = RegistrationExtract::Fn::Fn(Text, "Fixture.ts")
		.expect("the fixture is extracted");

	assert_eq!(Records.len(), 2, "two readable bindings become records");

	assert!(
		Records.iter().any(|Each| {
			Each.Service == "IFileService"
				&& Each.Kind == "Collection"
				&& Each.Lifecycle == "Instance"
		}),

		"a top-level services.set binding is a collection edge"
	);

	assert!(
		Records.iter().any(|Each| {
			Each.Service == "ILoggerService"
				&& Each.Kind == "Singleton"
				&& Each.Lifecycle == "Delayed"
		}),

		"a function-body registerSingleton keeps its lifecycle"
	);

	assert!(
		!Records.iter().any(|Each| Each.Service == "IServerTelemetryService"),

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

	assert_eq!(
		Receipt.Unsupported,

		Receipt.Candidate - Receipt.Recognized,

		"candidate == recognized + unsupported"
	);
}

use std::path::PathBuf;

use LibraryMaintain::Derive::{
	Command::Extract as CommandExtract,
	Registration::Extract as RegistrationExtract,
};
