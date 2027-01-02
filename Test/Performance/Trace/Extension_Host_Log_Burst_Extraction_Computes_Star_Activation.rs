//! # Test::Performance::Trace::Extension_Host_Log_Burst_Extraction_Computes_Star_Activation: the activation-event extractor yields the star startup burst latency and refuses a log without star activations.

/// The activation-event extractor yields the star startup burst latency and refuses a log without star activations.
#[test]
fn Extension_Host_Log_Burst_Extraction_Computes_Star_Activation() {
	let Root = Temporary("burst");

	let Path = Root.join("exthost.log");

	let Text = concat!(
		"2026-12-29 21:00:00.000 [info] Extension host with pid 1234 started\n",
		"2026-12-29 21:00:00.250 [info] ExtensionService#_doActivateExtension vscode.git, startup: true, activationEvent: 'onStartupFinished'\n",
		"2026-12-29 21:00:00.600 [info] ExtensionService#_doActivateExtension vscode.npm, startup: true, activationEvent: '*'\n",
		"2026-12-29 21:00:00.900 [info] ExtensionService#_doActivateExtension vscode.typescript-language-features, startup: true, activationEvent: '*'\n"
	);

	Hosted::File::Writes::WriteAtomic::Fn(&Path, Text).expect("write log");

	let Row =
		::PerformanceCore::Catalog::Find("activation.extension-host.burst")
			.expect("burst benchmark");

	let Values =
		LibraryMaintain::Performance::Trace::Collect(&Root, Row, Some(&Path))
			.expect("collect burst samples");

	assert_eq!(Values, vec![900]);

	let Without_Burst = Root.join("without-burst.log");

	Hosted::File::Writes::WriteAtomic::Fn(
		&Without_Burst,

		concat!(
			"2026-12-29 21:00:00.000 [info] Extension host with pid 1234 started\n",

			"2026-12-29 21:00:00.250 [info] ExtensionService#_doActivateExtension vscode.git, startup: true, activationEvent: 'onStartupFinished'\n"
		),
	)
	.expect("write log without burst");

	assert!(
		LibraryMaintain::Performance::Trace::Collect(
			&Root,
			Row,
			Some(&Without_Burst)
		)
		.is_err()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Support::Temporary::Fn as Temporary;
