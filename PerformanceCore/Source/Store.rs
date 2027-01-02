//! # PerformanceCore::Store: host-local performance reports in the existing stage cache
//!
//! ## Contract
//!
//! - `Manager(Root)`: the existing `Hosted::Stage::Cache::Manager_Of(Root)`
//!   stage-cache manager; no second cache root or parallel store is created.
//! - `Key(Name)`: one fixed `performance` namespace key for a report slot
//!   (`baseline` or `report`) with constant producer/source digests, so the
//!   existing manager validates the envelope and payload through
//!   `Hosted::Cache::Manager::Read::<Report>`/`Write`.
//! - `Read(Root, Name)`: returns `Some(Report)` on a validated hit, `None` on
//!   miss/stale, and `Err` on a corrupt entry or key failure.
//! - `Write(Root, Name, Report)`: atomically stores one typed
//!   `Hosted::Stage::Budget::Report` through the existing manager.
//! - `Read_As<T>` / `Write_As<T>`: the same validated slot read/write for any
//!   serde-typed payload stored in this namespace (for example the unified
//!   `Performance::Metrics::Report::Row::Struct`); `Read`/`Write` delegate
//!   here, so every performance payload shares one cache key, envelope and
//!   corruption rule.
//! - `MUST` keep structured reports in the existing cache owner instead of
//!   creating an internal JSON file under `Target` or a new store.
//!
//! ## Limits
//!
//! - Host-local and evictable by the stage-cache collection policy; a missing
//!   or stale baseline/report is no data, not a regression.
//! - Explicit `--Output`/`--Baseline` human-readable exports remain the
//!   caller's files and are not read by the gate.

/// The existing stage-cache manager for the Land root.
pub fn Manager(Root: &std::path::Path) -> Hosted::Cache::Manager::Manager {
	Hosted::Stage::Cache::Manager_Of(Root)
}

/// The fixed cache key for one performance report slot.
pub fn Key(Name: &str) -> Result<Hosted::Cache::Key::Key, String> {
	let Producer = Hosted::Stage::Digest_Text("land.performance.producer/1");

	let Source = Hosted::Stage::Digest_Text("land.performance.source/1");

	Hosted::Cache::Key::Key::Of(
		super::Contract::Namespace,
		Name,
		&Producer,
		&Source,
	)
}

/// Read one stored performance payload; miss or stale is `None`.
pub fn Read_As<T: serde::de::DeserializeOwned>(
	Root: &std::path::Path,

	Name: &str,
) -> Result<Option<T>, String> {
	let Key = Key(Name)?;

	match Manager(Root).Read::<T>(&Key) {
		Hosted::Cache::Manager::Read::Hit(Value) => Ok(Some(Value)),

		Hosted::Cache::Manager::Read::Miss
		| Hosted::Cache::Manager::Read::Stale => Ok(None),

		Hosted::Cache::Manager::Read::Corrupt => {
			Err(format!("performance entry `{Name}` is corrupt"))
		},
	}
}

/// Store one serde-typed performance payload atomically in the existing cache
/// owner.
pub fn Write_As<T: serde::Serialize>(
	Root: &std::path::Path,

	Name: &str,

	Value: &T,
) -> Result<(), String> {
	let Key = Key(Name)?;

	Manager(Root).Write(&Key, Value)
}

/// Read one stored performance report; miss or stale is `None`.
pub fn Read(
	Root: &std::path::Path,

	Name: &str,
) -> Result<Option<Hosted::Stage::Budget::Report>, String> {
	let Report = Read_As::<Hosted::Stage::Budget::Report>(Root, Name)?;

	match Report {
		Some(Report) => {
			if Report.Schema.as_str() != super::Contract::Schema {
				return Err(format!(
					"performance entry `{Name}` has schema `{}`",
					Report.Schema
				));
			}

			Ok(Some(Report))
		},

		None => Ok(None),
	}
}

/// Store one typed performance report atomically in the existing cache owner.
pub fn Write(
	Root: &std::path::Path,

	Name: &str,

	Report: &Hosted::Stage::Budget::Report,
) -> Result<(), String> {
	Write_As(Root, Name, Report)
}
