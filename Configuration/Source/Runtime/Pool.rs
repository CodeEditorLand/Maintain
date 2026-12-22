//! # Runtime::Pool: the executors every parallel pass shares
//!
//! ## Contract
//!
//! - `Fn(Items:&[Item], Work:Work) -> Type<Vec<Out>>`: run CPU or file work on
//!   the rayon pool, preserving input order and returning the first error in
//!   input order.
//! - `Each(Items:&[Item], Work:Work) -> Result<Vec<Out>, Cause>`: the same
//!   ordered executor for a work closure with its own error type.
//! - `Async(Items:Vec<Item>, Work:Arc<Work>) -> Type<Vec<Out>>`: run blocking
//!   work on the tokio blocking pool with `Limit()` workers.
//! - `Within(Items:Vec<Item>, Work:Arc<Work>, Workers:usize) ->
//!   Type<Vec<Out>>`: run blocking work on at most `Workers` workers, clamped
//!   to at least one and at most `Items.len()`, preserving input order.
//! - `Workers() -> usize`: the worker limit: `MAINTAIN_WORKERS` when it parses
//!   to a positive integer, else the machine's available parallelism, else 1.
//! - `MUST` preserve input order in every returned `Vec` (mechanism: ordered
//!   `collect` in `Fn`/`Each` and index-addressed `Slots` in `Within`).
//! - `MUST` report an error after the workers join rather than drop it;
//!   `Fn`/`Each` return the first failure in input order and `Within` returns a
//!   failure recorded in `Failure` (mechanism: `Result` and the `Failure`
//!   mutex).
//! - `MUST` size the rayon and tokio pools once from `Limit()` (mechanism:
//!   `OnceLock`).
//! - `MUST` give every rayon worker a 64 MiB stack (mechanism: `Stack`):
//!   parsing a deeply nested source recurses past the 2 MiB default only when
//!   the whole tree is walked on the pool.
//! - `MUST` run sequentially when the rayon pool cannot be built (mechanism:
//!   the `None` arm of `match Rayon()` in `Fn` and `Each`).
//! - `MUST` return `Err(Enum::Refused)` when the tokio runtime is unavailable
//!   or a slot is missing or poisoned (mechanism: `M!(Let_Some(...))` and the
//!   slot `match` arms).
//! - Refuses unbounded threads: workers are bounded by `Limit()` or the passed
//!   `Workers` (mechanism: `ThreadPoolBuilder::num_threads`, `worker_threads`
//!   and the `Workers` loop).
//!
//! ## Limits
//!
//! - Does not guarantee which failure `Within` reports when several workers
//!   fail; it stores whichever error last locks `Failure`.
//! - Does not cancel other workers after one item fails in `Within`; the
//!   failing worker stops and the others keep draining the queue.
//! - Does not bound memory: `Within` keeps every item clone and output slot in
//!   memory for the whole batch.
//!
//! Implementation detail: `Limit`, `Machine`, `Rayon` and `Runtime` are the
//! private pool helpers shared by `Fn`, `Each`, `Async`, `Within` and
//! `Workers`.

use std::sync::{
	Arc,
	Mutex,
	OnceLock,
	atomic::{AtomicUsize, Ordering},
};

use crossbeam_queue::ArrayQueue;

use rayon::prelude::*;

use crate::Runtime::Error::{Enum, Result::Type};

/// Run CPU or file work over every item, preserving the input order.
///
/// # Errors
///
/// Returns the first error from `Work` in input order, after all items have
/// been evaluated.
pub fn Fn<Item, Out, Work>(Items:&[Item], Work:Work) -> Type<Vec<Out>>
where
	Item: Sync,

	Out: Send,

	Work: Fn(&Item) -> Type<Out> + Sync, {

	let Done:Vec<Type<Out>> = match Rayon() {
		Some(Pool) => {
			Pool.install(|| Items.par_iter().map(|Each| Work(Each)).collect())
		},

		None => Items.iter().map(|Each| Work(Each)).collect(),
	};

	let mut Out:Vec<Out> = Vec::with_capacity(Done.len());

	for Each in Done {
		Out.push(Each?);
	}

	Ok(Out)
}

/// Run CPU or file work over every item, preserving the input order, where the
/// work reports its own failure type.
///
/// `Fn` exists for a pass whose failure is the crate's own error; this is the
/// same executor for a family that keeps a closed error enum of its own, so a
/// pass does not have to widen its vocabulary to be parallel.
///
/// # Errors
///
/// Returns the first `Err(Cause)` from `Work` in input order, after all items
/// have been evaluated.
pub fn Each<Item, Out, Cause, Work>(
	Items:&[Item],

	Work:Work,
) -> Result<Vec<Out>, Cause>
where
	Item: Sync,

	Out: Send,

	Cause: Send,

	Work: Fn(&Item) -> Result<Out, Cause> + Sync, {

	let Done:Vec<Result<Out, Cause>> = match Rayon() {
		Some(Pool) => {
			Pool.install(|| Items.par_iter().map(|Each| Work(Each)).collect())
		},

		None => Items.iter().map(|Each| Work(Each)).collect(),
	};

	let mut Out:Vec<Out> = Vec::with_capacity(Done.len());

	for Each in Done {
		match Each {
			Ok(Value) => Out.push(Value),

			// The first failure in the input's order is the one reported, so a
			// parallel pass names the same file a sequential one would.
			Err(Cause) => return Err(Cause),
		}
	}

	Ok(Out)
}

/// Run blocking work over owned items on the async runtime.
///
/// The items are owned because a `spawn_blocking` task must be `'static`;
/// a caller hands over the batches it already built, not a borrowed slice.
///
/// # Errors
///
/// Returns the error from `Work`, or `Enum::Refused` when the tokio runtime is
/// unavailable or an item is not run.
pub fn Async<Item, Out, Work>(
	Items:Vec<Item>,

	Work:Arc<Work>,
) -> Type<Vec<Out>>
where
	Item: Send + Sync + Clone + 'static,

	Out: Send + 'static,

	Work: Fn(&Item) -> Type<Out> + Send + Sync + 'static, {

	Within(Items, Work, Limit())
}

/// Run blocking work over owned items on at most `Workers` workers.
///
/// A pass whose items are themselves parallel - a child that starts several
/// threads of its own - is bounded here rather than by the machine's core
/// count: past the point where the children are competing for the same cores,
/// another worker makes every one of them slower.
///
/// # Errors
///
/// Returns the error from `Work`, or `Enum::Refused` when the tokio runtime is
/// unavailable, a worker panics, or a slot is missing or poisoned.
pub fn Within<Item, Out, Work>(
	Items:Vec<Item>,

	Work:Arc<Work>,

	Workers:usize,
) -> Type<Vec<Out>>
where
	Item: Send + Sync + Clone + 'static,

	Out: Send + 'static,

	Work: Fn(&Item) -> Type<Out> + Send + Sync + 'static, {

	if Items.is_empty() {
		return Ok(Vec::new());
	}

	let Count = Items.len();

	let Workers = Workers.max(1).min(Count);

	let Items = Arc::new(Items);

	let Queue:Arc<ArrayQueue<usize>> = Arc::new(ArrayQueue::new(Count));

	for Index in 0..Count {
		let _ = Queue.push(Index);
	}

	let Slots:Arc<Vec<Mutex<Option<Out>>>> =
		Arc::new((0..Count).map(|_| Mutex::new(None)).collect());

	let Failure:Arc<Mutex<Option<Enum>>> = Arc::new(Mutex::new(None));

	let Runtime = M!(Let_Some(Runtime(), Runtime, {
		return Err(Enum::Refused(
			"pool: tokio runtime unavailable".to_string(),
		));
	}));

	Runtime.block_on(async {
		let mut Handles = Vec::with_capacity(Workers);

		for _ in 0..Workers {
			let Items = Arc::clone(&Items);

			let Queue = Arc::clone(&Queue);

			let Slots = Arc::clone(&Slots);

			let Failure = Arc::clone(&Failure);

			let Work = Arc::clone(&Work);

			Handles.push(tokio::spawn(async move {
				loop {
					let Index = M!(Take_Some_Or(Queue.pop(), Index, break));

					let Item = Items[Index].clone();

					let Task = Arc::clone(&Work);

					let Done =
						match tokio::task::spawn_blocking(move || Task(&Item))
							.await
						{
							Ok(Done) => Done,

							Err(_) => {
								Err(Enum::Refused(
									"pool: a worker panicked".to_string(),
								))
							},
						};

					match Done {
						Ok(Value) => {
							match Slots[Index].lock() {
								Ok(mut Slot) => {
									*Slot = Some(Value);
								},

								Err(_) => {},
							}
						},

						Err(Cause) => {
							match Failure.lock() {
								Ok(mut Guard) => {
									*Guard = Some(Cause);
								},

								Err(_) => {},
							}

							break;
						},
					}
				}
			}));
		}

		for Each in Handles {
			let _ = Each.await;
		}
	});

	let Cause = match Failure.lock() {
		Ok(mut Guard) => Guard.take(),

		Err(_) => None,
	};

	match Cause {
		Some(Cause) => return Err(Cause),

		None => {},
	}

	let mut Done:Vec<Out> = Vec::with_capacity(Count);

	for Slot in Slots.iter() {
		match Slot.lock() {
			Ok(mut Slot) => {
				match Slot.take() {
					Some(Value) => Done.push(Value),

					None => {
						return Err(Enum::Refused(
							"pool: an item was not run".to_string(),
						));
					},
				}
			},

			Err(_) => {
				return Err(Enum::Refused(
					"pool: a slot was poisoned".to_string(),
				));
			},
		}
	}

	Ok(Done)
}

/// How many workers this run may start.
///
/// Public because the work-stealing walk sizes its deques from the same
/// number, so one environment variable bounds the pools.
pub fn Workers() -> usize { Limit() }

/// The worker limit read from `MAINTAIN_WORKERS`, else the machine.
fn Limit() -> usize {

	match std::env::var("MAINTAIN_WORKERS") {
		Ok(Value) => {
			match Value.trim().parse::<usize>() {
				Ok(Count) => {
					match Count {
						0 => Machine(),

						_ => Count,
					}
				},

				Err(_) => Machine(),
			}
		},

		Err(_) => Machine(),
	}
}

/// How many cores the machine reports.
fn Machine() -> usize {

	match std::thread::available_parallelism() {
		Ok(Count) => Count.get(),

		Err(_) => 1,
	}
}

/// The stack size every rayon worker gets.
///
/// A parser recursing over a deeply nested source can exhaust the 2 MiB
/// default thread stack: measured on this tree, `syn` and `oxc_parser` each
/// overflowed only when the whole tree was walked on the pool. A worker stack
/// is virtual and committed lazily, so the larger reservation costs nothing
/// until it is used.
const Stack:usize = 64 * 1024 * 1024;

/// The rayon pool, sized once from `Limit`.
fn Rayon() -> Option<&'static rayon::ThreadPool> {

	static Threads:OnceLock<Option<rayon::ThreadPool>> = OnceLock::new();

	Threads
		.get_or_init(|| {
			rayon::ThreadPoolBuilder::new()
				.num_threads(Limit())
				.stack_size(Stack)
				.build()
				.ok()
		})
		.as_ref()
}

/// The tokio runtime, sized once from `Limit`.
fn Runtime() -> Option<&'static tokio::runtime::Runtime> {

	static Tokio:OnceLock<Option<tokio::runtime::Runtime>> = OnceLock::new();

	Tokio
		.get_or_init(|| {
			tokio::runtime::Builder::new_multi_thread()
				.worker_threads(Limit())
				.max_blocking_threads(Limit())
				.enable_all()
				.build()
				.ok()
		})
		.as_ref()
}
