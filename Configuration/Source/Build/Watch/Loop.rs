//! # Build::Watch::Loop: one watch-loop data type (struct + impl)
//!
//! ## Contract
//!
//! - `Struct`: the former `Watch::Loop` struct and impl methods verbatim.
//!
//! ## Limits
//!
//! - Data/method leaf only.

/// One debounced watch scope wired to the change-driven incremental loop.
pub struct Struct {
	Root: PathBuf,

	Watch: Hosted::Watch::Session::Session,

	DryRun: bool,
}

impl Struct {
	/// Opens a watch loop over the shared system clock.
	pub fn New(
		Root: &Path,

		Options: Hosted::Debounce::Options::Options,

		DryRun: bool,
	) -> Self {
		Self {
			Root: Root.to_path_buf(),

			Watch: Hosted::Watch::Session::Session::New(Options),

			DryRun,
		}
	}

	/// Opens a watch loop over an injected clock.
	pub fn With_Clock(
		Root: &Path,

		Options: Hosted::Debounce::Options::Options,

		Clock: Arc<dyn Hosted::Time::Clock::Clock>,

		DryRun: bool,
	) -> Self {
		Self {
			Root: Root.to_path_buf(),

			Watch: Hosted::Watch::Session::Session::With_Clock(Options, Clock),

			DryRun,
		}
	}

	/// Default debounce options (`250 ms`, `4096` pending paths).
	pub fn Default_Options() -> Hosted::Debounce::Options::Options {
		Hosted::Debounce::Options::Options::New(
			Duration::from_millis(Default_Delay_Millis),
			Default_Capacity,
		)
	}

	/// The watched Land root.
	pub fn Root(&self) -> &Path { &self.Root }

	/// Forward one watch event to the shared debounced session.
	pub fn Submit(
		&mut self,

		Event: Hosted::Watch::Event::Event,
	) -> Hosted::Watch::Submit_Outcome::Submit_Outcome {
		self.Watch.Submit(Event)
	}

	/// The earliest remaining delay and its generation, or `None`.
	pub fn Arm_After(&self) -> Option<Hosted::Debounce::Arm::Arm> {
		self.Watch.Arm_After()
	}

	/// The current timer generation.
	pub fn Generation(&self) -> u64 { self.Watch.Generation() }

	/// Number of pending paths.
	pub fn Pending(&self) -> usize { self.Watch.Pending() }

	/// Whether the watch scope has been disposed.
	pub fn Is_Closed(&self) -> bool { self.Watch.Is_Closed() }

	/// Permanently close the watch scope and discard pending events.
	pub fn Dispose(&mut self) -> Hosted::Debounce::Dispose_Outcome::Dispose_Outcome {
		self.Watch.Dispose()
	}

	/// Read-only view of the shared watch session.
	pub fn Watch(&self) -> &Hosted::Watch::Session::Session { &self.Watch }

	/// Tick the shared session; when events age, normalize the batch, map the
	/// plan and run only the affected work.
	pub fn Pump(&mut self, Generation: u64) -> Pump_Outcome {
		match self.Watch.Tick(Generation) {
			Hosted::Watch::Tick_Outcome::Tick_Outcome::Ready { Events } => {
				let Batch = Batch::From_Events(&self.Root, &Events);

				let Result = Map(&self.Root, &Batch)
					.and_then(|Plan| Run(&self.Root, &Plan, self.DryRun));

				Pump_Outcome::Ready { Batch, Result }
			},

			Hosted::Watch::Tick_Outcome::Tick_Outcome::Pending => Pump_Outcome::Pending,

			Hosted::Watch::Tick_Outcome::Tick_Outcome::Stale => Pump_Outcome::Stale,

			Hosted::Watch::Tick_Outcome::Tick_Outcome::Closed => Pump_Outcome::Closed,
		}
	}

	/// Drain every pending event in ascending path order, map and run.
	pub fn Flush(&mut self) -> Result<Report, String> {
		let Events = self.Watch.Flush();

		let Batch = Batch::From_Events(&self.Root, &Events);

		let Plan = Map(&self.Root, &Batch)?;

		Run(&self.Root, &Plan, self.DryRun)
	}
}


use super::Map::Fn as Map;
use super::Run::Fn as Run;
use super::Default_Delay_Millis::Const as Default_Delay_Millis;
use super::Default_Capacity::Const as Default_Capacity;
use super::Batch::Struct as Batch;
use super::Plan::Struct as Plan;
use super::Report::Struct as Report;
use super::Pump_Outcome::Enum as Pump_Outcome;

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
