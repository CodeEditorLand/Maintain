//! # Test::Performance::Trace::Extension_Host_Log_Extraction_Computes_Max_Activation: the existing segment parser yields the maximum activation latency from host start.

/// The existing segment parser yields the maximum activation latency from host start.
#[test]
fn Extension_Host_Log_Extraction_Computes_Max_Activation() {
	let Root = Temporary("log");

	let Path = Root.join("exthost.log");

	let Text = concat!(
		"2026-12-29 21:00:00.000 [info] Extension host with pid 1234 started\n",
		"2026-12-29 21:00:00.250 [info] ExtensionService#_doActivateExtension vscode.git, startup: true, activationEvent: 'onStartupFinished'\n",
		"2026-12-29 21:00:00.750 [info] ExtensionService#_doActivateExtension vscode.npm, startup: true, activationEvent: '*'\n"
	);

	Hosted::File::Writes::WriteAtomic::Fn(&Path, Text).expect("write log");

	let Row = ::PerformanceCore::Catalog::Find("activation.extension-host")
		.expect("activation benchmark");

	let Values =
		LibraryMaintain::Performance::Trace::Collect(&Root, Row, Some(&Path))
			.expect("collect activation samples");

	assert_eq!(Values, vec![750]);

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Support::Temporary::Fn as Temporary;
