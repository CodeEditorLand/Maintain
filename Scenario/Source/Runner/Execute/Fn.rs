//! # Scenario::Runner::Execute::Fn: dispatch one typed action to its handler
//!
//! ## Contract
//!
//! - `Fn(Step, Context, State) -> Outcome::Struct`: matches `Step.Action` and
//!   delegates to the one handler leaf for that action; the dispatcher owns no
//!   action behavior of its own.
//!
//! ## Limits
//!
//! - Sequential on the calling thread; no retry and no step timer.

/// Executes one typed action.
pub(in crate::Runner) fn Fn(
	Step: &Step,
	Context: &Context,
	State: &mut State,
) -> Outcome {
	match Step.Action {
		Action::Note => super::Assertion::Note::Fn(Step, Context),

		Action::AssertEqual => super::Assertion::AssertEqual::Fn(Step, Context),

		Action::Assert => super::Assertion::Assert::Fn(Step, Context, State),

		Action::ConformanceAssert => {
			super::Assertion::ConformanceAssert::Fn(Step, Context, State)
		},

		Action::Observe => super::Adapter::Observe::Fn(Step, Context, State),

		Action::ReplRequest => {
			super::Adapter::ReplRequest::Fn(Step, Context, State)
		},

		Action::ReplEvaluate => {
			super::Adapter::ReplEvaluate::Fn(Step, Context, State)
		},

		Action::CDPEvaluate => {
			super::Adapter::CDPEvaluate::Fn(Step, Context, State)
		},

		Action::WorkbenchCommand => {
			super::Adapter::WorkbenchCommand::Fn(Step, Context, State)
		},

		Action::HTTPGet => super::Adapter::HTTPGet::Fn(Step, Context, State),

		Action::LogLocate => super::Log::LogLocate::Fn(Step, Context, State),

		Action::LogAnalyze => super::Log::LogAnalyze::Fn(Step, Context, State),

		Action::ProcessRun => {
			super::Process::ProcessRun::Fn(Step, Context, State)
		},

		Action::ProcessLaunch => {
			super::Process::ProcessLaunch::Fn(Step, Context, State)
		},

		Action::PackagedLaunch => {
			super::Process::PackagedLaunch::Fn(Step, Context, State)
		},

		Action::ExtensionSuite => {
			super::Process::ExtensionSuite::Fn(Step, Context, State)
		},

		Action::FixtureWorkspace => {
			super::Fixture::FixtureWorkspace::Fn(Step, Context, State)
		},

		Action::ExtensionFixture => {
			super::Fixture::ExtensionFixture::Fn(Step, Context, State)
		},

		Action::GitFixture => {
			super::Fixture::GitFixture::Fn(Step, Context, State)
		},

		Action::GitObserve => {
			super::Fixture::GitObserve::Fn(Step, Context, State)
		},

		Action::GitStage => super::Fixture::GitStage::Fn(Step, Context, State),

		Action::GitUnstage => {
			super::Fixture::GitUnstage::Fn(Step, Context, State)
		},

		Action::PackageBinding => {
			super::Parity::PackageBinding::Fn(Step, Context, State)
		},

		Action::Diagnostics => super::Diagnostics::Fn(Step, Context, State),

		Action::ParityEnvironment => {
			super::Parity::ParityEnvironment::Fn(Step, Context, State)
		},

		Action::ParityPackage => {
			super::Parity::ParityPackage::Fn(Step, Context, State)
		},

		Action::ParityExtension => {
			super::Parity::ParityExtension::Fn(Step, Context, State)
		},

		Action::ParityPlan => {
			super::Parity::ParityPlan::Fn(Step, Context, State)
		},

		Action::ParityReport => {
			super::Parity::ParityReport::Fn(Step, Context, State)
		},
	}
}

use crate::{
	Model::{Action, Step},
	Runner::{
		Context::Struct as Context,
		Outcome::Struct as Outcome,
		State::Struct as State,
	},
};
