//! # Test::Watch::Loop::LoopForwardsEventsRejectsStaleTicksAndFlushesThePlan: the loop forwards events, rejects stale ticks and flushes the plan.

/// The loop forwards events, rejects stale ticks and flushes the plan.
#[test]
fn LoopForwardsEventsRejectsStaleTicksAndFlushesThePlan() {
	let Root = Repo_Root();

	let mut Watch_Loop = Loop::New(&Root, Loop::Default_Options(), true);

	assert!(matches!(Watch_Loop.Pump(999), Pump_Outcome::Stale));

	assert_eq!(
		Watch_Loop.Submit(Hosted::Watch::Event::Event {
			Path: Root.join("Target").join("Knowledge.redb"),
			Kind: Hosted::Watch::Kind::Kind::Modify,
		}),
		Hosted::Watch::Submit_Outcome::Submit_Outcome::Ignored
	);

	assert_eq!(
		Watch_Loop.Submit(Hosted::Watch::Event::Event {
			Path: Root.join("Element/Maintain/Configuration/Source/Gate.rs"),
			Kind: Hosted::Watch::Kind::Kind::Modify,
		}),
		Hosted::Watch::Submit_Outcome::Submit_Outcome::Accepted
	);

	let Report = Watch_Loop.Flush().expect("flush dry run");

	assert!(Report.Dry_Run);

	assert_eq!(Report.Stages, 3);

	let _ = Watch_Loop.Dispose();

	assert!(Watch_Loop.Is_Closed());
}

use LibraryMaintain::Build::Watch::{Loop::Struct as Loop, Pump_Outcome::Enum as Pump_Outcome};

use crate::Support::Repo_Root::Fn as Repo_Root;
