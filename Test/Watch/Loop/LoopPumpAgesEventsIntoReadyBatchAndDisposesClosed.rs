//! # Test::Watch::Loop::LoopPumpAgesEventsIntoReadyBatchAndDisposesClosed: the loop pump ages events into a ready batch and disposes closed.

/// The loop pump ages events into a ready batch and disposes closed.
#[test]
fn LoopPumpAgesEventsIntoReadyBatchAndDisposesClosed() {
	let Clock = std::sync::Arc::new(Hosted::Time::Manual_Clock::Manual_Clock::New(0));

	let Root = Repo_Root();

	let mut Watch_Loop =
		Loop::With_Clock(&Root, Loop::Default_Options(), Clock.clone(), true);

	assert_eq!(Watch_Loop.Root(), Root.as_path());

	assert!(Watch_Loop.Arm_After().is_none());

	assert_eq!(Watch_Loop.Pending(), 0);

	assert_eq!(
		Watch_Loop.Submit(Hosted::Watch::Event::Event {
			Path: Root.join("Target").join("Knowledge.redb"),

			Kind: Hosted::Watch::Kind::Kind::Modify,
		}),
		Hosted::Watch::Submit_Outcome::Submit_Outcome::Ignored
	);

	assert_eq!(Watch_Loop.Pending(), 0);

	assert!(Watch_Loop.Arm_After().is_none());

	let Ignored = Watch_Loop.Flush().expect("ignored flush dry run");

	assert!(Ignored.Dry_Run);

	assert_eq!(Ignored.Stages, 0);

	assert!(Ignored.Passed);

	assert!(Ignored.Impact.is_none());

	assert_eq!(
		Watch_Loop.Submit(Hosted::Watch::Event::Event {
			Path: Root.join("Element/Maintain/Configuration/Source/Gate.rs"),

			Kind: Hosted::Watch::Kind::Kind::Modify,
		}),
		Hosted::Watch::Submit_Outcome::Submit_Outcome::Accepted
	);

	let Arm = Watch_Loop.Arm_After().expect("pending event arms");

	assert_eq!(Arm.Delay, std::time::Duration::from_millis(250));

	assert_eq!(Watch_Loop.Pending(), 1);

	assert_eq!(Watch_Loop.Pump(Arm.Generation), Pump_Outcome::Pending);

	Clock.Advance_Millis(250);

	let Ready = Watch_Loop.Pump(Arm.Generation);

	match Ready {
		Pump_Outcome::Ready { Batch, Result } => {
			assert_eq!(
				Batch.Paths,
				vec![String::from(
					"Element/Maintain/Configuration/Source/Gate.rs"
				)]
			);

			let Report = Result.expect("dry plan run");

			assert!(Report.Dry_Run);

			assert_eq!(Report.Stages, 3);
		},

		Other => panic!("expected ready pump outcome, got {Other:?}"),
	}

	assert_eq!(Watch_Loop.Pending(), 0);

	assert!(Watch_Loop.Arm_After().is_none());

	let Empty = Watch_Loop.Flush().expect("empty flush dry run");

	assert!(Empty.Dry_Run);

	assert_eq!(Empty.Stages, 0);

	assert!(Empty.Passed);

	let _ = Watch_Loop.Dispose();

	assert!(Watch_Loop.Is_Closed());

	assert!(Watch_Loop.Arm_After().is_none());

	assert_eq!(Watch_Loop.Pending(), 0);

	assert_eq!(
		Watch_Loop.Submit(Hosted::Watch::Event::Event {
			Path: Root.join("Element/Maintain/Configuration/Source/Gate.rs"),

			Kind: Hosted::Watch::Kind::Kind::Modify,
		}),
		Hosted::Watch::Submit_Outcome::Submit_Outcome::Closed
	);

	assert_eq!(Watch_Loop.Pump(999), Pump_Outcome::Closed);
}

use LibraryMaintain::Build::Watch::{Loop::Struct as Loop, Pump_Outcome::Enum as Pump_Outcome};

use crate::Support::Repo_Root::Fn as Repo_Root;
