//! # Test::Scenario::Log::Parses_The_Last_Run_Segment: the segment parser takes the last host start, counts failed activations, proposal violations and git errors and ignores an earlier run.

/// The segment parser takes the last host start, counts failed activations, proposal violations and git errors and ignores an earlier run.
#[test]
fn Parses_The_Last_Run_Segment() {
	let Segment = ::Scenario::Log::Segment::Parse(
		concat!(
			"2026-12-28 09:00:00.000 [info] Extension host with pid 1000 started\n",
			"2026-12-28 09:00:01.000 [error] stale old run error\n",
			"2026-12-28 10:00:00.000 [info] Extension host with pid 4321 started\n",
			"2026-12-28 10:00:01.000 [info] ExtensionService#_doActivateExtension vscode.git, startup: true, activationEvent: 'onStartupFinished'\n",
			"2026-12-28 10:00:02.000 [error] Activating extension esbenp.prettier-vscode failed due to an error:\n",
			"Error: Extension 'esbenp.prettier-vscode' CANNOT use API proposal: notebookContentProvider\n",
			"2026-12-28 10:00:03.000 [error] [vscode.git] provider FAILED with error: spawn git ENOENT\n",
			"2026-12-28 10:00:04.000 [info] Extension 'vscode.git' is already registered\n",
			"2026-12-28 10:00:05.000 [warn] Extension 'ms-vscode.js-debug' CANNOT use API proposal: debugVisualization\n",
			"2026-12-28 10:00:06.000 [error] Prettier server crashed\n",
			"2026-12-28 10:00:07.000 [error] Prettier server crashed\n",
		),
		40,
	);

	assert!(Segment.Found);

	assert_eq!(
		Segment.Start.as_ref().map(|Value| Value.Process_ID),
		Some(4321)
	);

	assert_eq!(Segment.Activation_Events.len(), 1);

	assert_eq!(Segment.Failed_Activations.len(), 1);

	assert_eq!(
		Segment.Failed_Activations[0].Proposal.as_deref(),
		Some("notebookContentProvider")
	);

	assert_eq!(Segment.Proposal_Violations.len(), 1);

	assert_eq!(Segment.Duplicate_Registrations.len(), 1);

	assert_eq!(Segment.Git_Provider_Failures.len(), 1);

	assert_eq!(Segment.Error_Line_Count, 3);

	assert_eq!(Segment.Prettier_Error_Line_Count, 2);

	assert_eq!(Segment.Git_Error_Line_Count, 1);
}
