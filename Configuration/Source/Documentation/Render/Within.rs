//! # Documentation::Render::Within: How many trees one render builds at once
//!
//! ## Contract
//!
//! - `Resolve(Resources, Override) -> usize`: the memory-aware bound for
//!   concurrent rustdoc trees, resolved through
//!   `Hosted::Execution::Worker::Resolve` with the `Cargo` workload's declared
//!   per-worker working-set estimate, the measured available-memory snapshot
//!   and the `MAINTAIN_WORKERS` explicit override.
//! - `Fn() -> usize`: `Resolve` over the current host resources and the
//!   `MAINTAIN_WORKERS` override.
//! - `Jobs() -> usize`: Cargo jobs per tree so concurrent trees share the
//!   memory-aware `Cargo` job budget (`Hosted::Execution::Worker::Cargo_Jobs`)
//!   instead of each child spawning a full host's worth of compiler jobs.
//! - Each Element tree has its own `Documentation/Rust` target directory, so
//!   trees are independent and safe to render concurrently within this bound.
//!
//! ## Limits
//!
//! - The memory snapshot is host-wide and advisory; one worker never exceeds
//!   CPU parallelism and the count is always at least one.

/// How many trees one render builds at once from measured resources.
pub fn Resolve(
	Resources: Hosted::Execution::Worker::Resources,
	Override: Option<u64>,
) -> usize {
	Hosted::Execution::Worker::Resolve(
		Hosted::Execution::Worker::Workload::Cargo,
		Resources,
		Override,
	)
	.max(1)
}

/// How many trees one render builds at once on the current host.
pub fn Fn() -> usize {
	Hosted::Execution::Worker::Resolve_Environment(
		Hosted::Execution::Worker::Workload::Cargo,
		Hosted::Environment::Typed::ReadMaintainWorkers(),
	)
	.max(1)
}

/// Cargo jobs per tree so concurrent trees share the Cargo job budget.
pub fn Jobs() -> usize {
	let Workers = Fn();

	let Cargo = Hosted::Execution::Worker::Cargo_Jobs();

	(Cargo / Workers).max(1)
}
