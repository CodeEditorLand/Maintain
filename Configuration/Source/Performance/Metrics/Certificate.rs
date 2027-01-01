//! # Performance::Metrics::Certificate: process-local certificate outcome cache observability
//!
//! ## Contract
//!
//! - `Row`: the certificate outcome cache projection over the Maintain
//!   `Validate::Certificate` outcome cache events: total `Hits` (cached pass
//!   replayed), `Misses` (probe miss or uncacheable identity), `Rechecks`
//!   (full/release/explicit recheck bypass), `Recorded` (new passing outcomes
//!   written) and the per-certificate rows sorted by certificate path.
//! - `Event`: the closed event vocabulary (`Hit`, `Miss`, `Recheck`,
//!   `Recorded`).
//! - `Collector`: one pure accumulator (`Record`, `Snapshot`, `Clear`);
//!   `Shared()` is the one process-local instance `Validate::Certificate`
//!   publishes into and `Record` is the best-effort convenience wrapper.
//! - `Snapshot` returns `None` when no certificate outcome event was recorded,
//!   so absent telemetry stays absent/incomparable rather than zero.
//! - `MUST` be pure counters plus one process-local mutex: no timers, files,
//!   second cache, table or host-specific threshold. The shared verification
//!   ledger remains `Validate::Incremental`/`Hosted::Stage::Cache`.
//!
//! ## Limits
//!
//! - Process-local snapshot of one process; cross-process comparisons pair
//!   reports from the same run class. `Recorded` counts a written pass marker;
//!   a failed verification records nothing and is not counted as recorded.

/// One certificate path's outcome cache event counts.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Certificate_Row {
	/// Certificate path (Land-root relative).
	pub Name: String,

	/// Cached passes replayed.
	pub Hits: u64,

	/// Probes that missed or identities that could not be cached.
	pub Misses: u64,

	/// Full/release/explicit recheck bypasses.
	pub Rechecks: u64,

	/// Passing outcomes written to the shared ledger.
	pub Recorded: u64,
}

/// Certificate outcome cache event counts across one process.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Row {
	/// Total cached passes replayed.
	pub Hits: u64,

	/// Total probe misses and uncacheable identities.
	pub Misses: u64,

	/// Total recheck bypasses.
	pub Rechecks: u64,

	/// Total passing outcomes recorded.
	pub Recorded: u64,

	/// Per-certificate rows sorted by name.
	pub Certificates: Vec<Certificate_Row>,
}

impl Row {
	/// Whether no certificate outcome event has been recorded.
	pub fn Is_Empty(&self) -> bool {
		self.Hits == 0
			&& self.Misses == 0
			&& self.Rechecks == 0
			&& self.Recorded == 0
			&& self.Certificates.is_empty()
	}
}

/// One certificate outcome cache event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
	/// A cached passing outcome was replayed.
	Hit,

	/// The probe missed or the identity was not cacheable.
	Miss,

	/// A full/release/explicit recheck bypassed the cache.
	Recheck,

	/// A passing outcome was written to the shared ledger.
	Recorded,
}

/// Pure accumulator for certificate outcome cache events.
#[derive(Clone, Debug, Default)]
pub struct Collector {
	Row: Row,
}

impl Collector {
	/// Record one certificate outcome cache event for `Name`.
	pub fn Record(&mut self, Name: &str, Event: Event) {
		match Event {
			Event::Hit => self.Row.Hits += 1,

			Event::Miss => self.Row.Misses += 1,

			Event::Recheck => self.Row.Rechecks += 1,

			Event::Recorded => self.Row.Recorded += 1,
		}

		let Index =
			self.Row.Certificates.iter().position(|Each| Each.Name == Name);

		let Entry = match Index {
			Some(Index) => &mut self.Row.Certificates[Index],

			None => {
				self.Row.Certificates.push(Certificate_Row {
					Name: Name.to_string(),

					..Certificate_Row::default()
				});

				self.Row
					.Certificates
					.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

				let Index = self
					.Row
					.Certificates
					.iter()
					.position(|Each| Each.Name == Name)
					.unwrap_or(0);

				&mut self.Row.Certificates[Index]
			},
		};

		match Event {
			Event::Hit => Entry.Hits += 1,

			Event::Miss => Entry.Misses += 1,

			Event::Recheck => Entry.Rechecks += 1,

			Event::Recorded => Entry.Recorded += 1,
		}
	}

	/// Snapshot the row when at least one event was recorded.
	pub fn Snapshot(&self) -> Option<Row> {
		match self.Row.Is_Empty() {
			true => None,

			false => Some(self.Row.clone()),
		}
	}

	/// Clear every recorded counter.
	pub fn Clear(&mut self) { self.Row = Row::default(); }
}

fn Shared() -> &'static std::sync::Mutex<Collector> {
	static SHARED: std::sync::OnceLock<std::sync::Mutex<Collector>> =
		std::sync::OnceLock::new();

	SHARED.get_or_init(|| std::sync::Mutex::new(Collector::default()))
}

fn Lock() -> std::sync::MutexGuard<'static, Collector> {
	Shared().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner())
}

/// Record one certificate outcome cache event in the shared collector.
pub fn Record(Name: &str, Event: Event) { Lock().Record(Name, Event); }

/// Snapshot the shared process-local certificate outcome cache counters.
pub fn Snapshot() -> Option<Row> { Lock().Snapshot() }

/// Clear the shared process-local certificate outcome cache counters.
pub fn Clear() { Lock().Clear(); }

#[cfg(test)]
mod Test {
	use super::{Collector, Event, Row};

	#[test]
	fn CollectorRecordsTotalsAndPerCertificateRows() {
		let mut Collector = Collector::default();

		assert_eq!(Collector.Snapshot(), None);

		Collector.Record("Cert.B.json", Event::Miss);

		Collector.Record("Cert.A.json", Event::Hit);

		Collector.Record("Cert.A.json", Event::Recorded);

		Collector.Record("Cert.A.json", Event::Recheck);

		let Row = Collector.Snapshot().expect("snapshot");

		assert_eq!(Row.Hits, 1);

		assert_eq!(Row.Misses, 1);

		assert_eq!(Row.Rechecks, 1);

		assert_eq!(Row.Recorded, 1);

		assert_eq!(
			Row.Certificates
				.iter()
				.map(|Each| Each.Name.as_str())
				.collect::<Vec<_>>(),
			vec!["Cert.A.json", "Cert.B.json"]
		);

		assert_eq!(Row.Certificates[0].Hits, 1);

		assert_eq!(Row.Certificates[0].Recorded, 1);

		assert_eq!(Row.Certificates[0].Rechecks, 1);

		assert_eq!(Row.Certificates[1].Misses, 1);

		Collector.Clear();

		assert_eq!(Collector.Snapshot(), None);

		assert_eq!(Row::default().Is_Empty(), true);
	}
}
