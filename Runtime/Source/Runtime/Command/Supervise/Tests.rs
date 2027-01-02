// # Runtime::Command::Supervise::Tests: debounce, cooldown and bounded-restart decisions for a supervised child

use std::time::Duration;

use super::*;

/// A small deterministic policy for the decision tests.
fn Bounds() -> Policy::Struct {
	Policy::Struct {
		Debounce: Duration::from_millis(300),

		Poll: Duration::from_millis(50),

		Cooldown: Duration::from_millis(500),

		StopTimeout: Duration::from_secs(2),

		MaxRestarts: 2,
	}
}

/// A burst of changes restarts once, only after the quiet period.
#[test]
fn DebouncesABurstUntilQuiet() {
	let Base = Duration::ZERO;

	let mut State = Decision::Struct::New(&Bounds(), 0);

	assert_eq!(State.Observe(0, Base), Decision::Action::Wait);

	assert_eq!(
		State.Observe(1, Base + Duration::from_millis(100)),
		Decision::Action::Wait
	);

	assert_eq!(
		State.Observe(1, Base + Duration::from_millis(350)),
		Decision::Action::Wait,
		"the debounce has not elapsed since the change"
	);

	assert_eq!(
		State.Observe(2, Base + Duration::from_millis(400)),
		Decision::Action::Wait,
		"a newer generation resets the debounce"
	);

	assert_eq!(
		State.Observe(2, Base + Duration::from_millis(699)),
		Decision::Action::Wait
	);

	assert_eq!(
		State.Observe(2, Base + Duration::from_millis(700)),
		Decision::Action::Restart
	);

	assert_eq!(
		State.Observe(2, Base + Duration::from_millis(750)),
		Decision::Action::Wait,
		"one restart per change batch"
	);
}

/// A quiet generation never restarts, however long the child runs.
#[test]
fn AQuietGenerationNeverRestarts() {
	let Base = Duration::ZERO;

	let mut State = Decision::Struct::New(&Bounds(), 7);

	assert_eq!(State.Observe(7, Base), Decision::Action::Wait);

	assert_eq!(
		State.Observe(7, Base + Duration::from_secs(60)),
		Decision::Action::Wait
	);
}

/// The cooldown separates two restarts even when changes keep arriving.
#[test]
fn CooldownSeparatesRestarts() {
	let Base = Duration::ZERO;

	let mut State = Decision::Struct::New(&Bounds(), 0);

	assert_eq!(State.Observe(1, Base), Decision::Action::Wait);

	assert_eq!(
		State.Observe(1, Base + Duration::from_millis(300)),
		Decision::Action::Restart
	);

	assert_eq!(
		State.Observe(2, Base + Duration::from_millis(350)),
		Decision::Action::Wait
	);

	assert_eq!(
		State.Observe(2, Base + Duration::from_millis(650)),
		Decision::Action::Wait,
		"the cooldown is measured from the last restart"
	);

	assert_eq!(
		State.Observe(2, Base + Duration::from_millis(800)),
		Decision::Action::Restart
	);
}

/// The restart budget is bounded: after the cap the current child is kept.
#[test]
fn RestartBudgetIsBounded() {
	let Base = Duration::ZERO;

	let mut State = Decision::Struct::New(&Bounds(), 0);

	let mut Now = Base;

	let mut Restarts = 0usize;

	let mut Exhausted = false;

	for Generation in 1..=5u64 {
		Now += Duration::from_millis(100);

		assert_eq!(State.Observe(Generation, Now), Decision::Action::Wait);

		Now += Duration::from_millis(300);

		match State.Observe(Generation, Now) {
			Decision::Action::Restart => {
				Restarts += 1;
			},

			Decision::Action::Exhausted => {
				Exhausted = true;

				break;
			},

			Decision::Action::Wait => panic!("the debounce elapsed"),
		}

		Now += Duration::from_millis(500);
	}

	assert_eq!(Restarts, 2, "MaxRestarts caps the restarts");

	assert!(Exhausted, "the next change reports the spent budget");
}

/// A child that exits on its own is returned through the Hosted::Process owner
/// and never restarted.
#[test]
fn Supervises_A_Child_That_Exits_On_Its_Own() {
	use std::sync::atomic::AtomicU64;

	let Generation = AtomicU64::new(0);

	let Policy = Bounds();

	let Spawn = || -> Result<Hosted::Process::Child::Child, Hosted::Process::Error::Error> {
		let Specification = if cfg!(windows) {
			Hosted::Process::Specification::Specification::New("cmd")
				.With_Arguments(["/C", "exit", "0"])
		} else {
			Hosted::Process::Specification::Specification::New("sh")
				.With_Arguments(["-c", "exit 0"])
		};

		Hosted::Process::Spawn::Live(
			&Specification,
			Hosted::Platform::Process::Ownership::Policy::Enum::Owned,
			None,
		)
	};

	let Outcome =
		Fn(Spawn, &Generation, &Policy).expect("supervise natural exit");

	assert_eq!(Outcome.ExitCode, Some(0));

	assert!(Outcome.Success);
}
