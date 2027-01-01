//! # Test::Knowledge::ExtractorEnvironment::Extractor::Discard_Pinned_ProgressReport: The pinned discard ack yields its reason.

/// The pinned discard ack yields its reason.
#[test]
fn Discard_Pinned_ProgressReport() {

	let Relative = "Element/Mountain/Configuration/Source/IPC/\
	                WindServiceHandlers/Editor/UI/Progress/ProgressReport.rs";

	let Text = crate::Support::Land::Fn(Relative);

	let Rows = DiscardExtract::Fn::Fn(&Text, Relative)
		.expect("the pinned file parses");

	assert!(
		Rows.iter().any(|Each| Each.Reason == "UI:ProgressReport"),

		"the ack reason is read: {Rows:?}"
	);
}
