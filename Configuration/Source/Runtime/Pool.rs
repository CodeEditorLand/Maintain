//! # Runtime::Pool: the two executors every parallel pass shares
//!
//! ## What this is
//!
//! Two executors over the same contract: a slice of work, a closure, and a
//! result in the input's order. `Fn` runs CPU and file work on rayon's
//! work-stealing pool; `Async` runs blocking work - a child process, a git
//! call - on the tokio runtime with one `spawn_blocking` per item.
//!
//! ## Why it exists
//!
//! The tree passes are thousands of independent files and batches. Running
//! them one at a time leaves every core but one idle, and a pool per pass
//! would oversubscribe the machine. One executor, sized once from the
//! machine, is the shape every pass reuses.
//!
//! The split is the kind of work, not the kind of pass. A pass that reads
//! and rewrites a file is CPU and page-cache work and belongs on rayon; a
//! pass that waits on a child or on libgit2 is blocking IO and belongs on
//! the runtime's blocking pool, so a waiting worker does not hold a rayon
//! thread. Nothing here knows what a formatter is.
//!
//! ## What it refuses
//!
//! - A thread per item: the workers are bounded, the items are not.
//! - An unordered result: the output keeps the input's order, so a parallel
//!   pass and a sequential one print the same report.
//! - A lost failure: the first error is returned after the workers join, rather
//!   than being folded into the successes.
//! - An unbounded default: `Limit` reads `MAINTAIN_WORKERS`, else the machine's
//!   parallelism, else one.
//!
//! Implementation detail: `Limit`, `Machine`, `Rayon` and `Runtime` are the
//! executors' own, used only by `Fn`, `Async` and `Within`.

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

	let Some(Runtime) = Runtime() else {
		return Err(Enum::Refused(
			"pool: tokio runtime unavailable".to_string(),
		));
	};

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
					let Index = match Queue.pop() {
						Some(Index) => Index,

						None => break,
					};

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
/// number, so one environment variable bounds both executors.
pub fn Workers() -> usize { Limit() }

/// How many workers this run may start.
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

/// The rayon pool, sized once from `Limit`.
fn Rayon() -> Option<&'static rayon::ThreadPool> {
	static Threads:OnceLock<Option<rayon::ThreadPool>> = OnceLock::new();

	Threads
		.get_or_init(|| {
			rayon::ThreadPoolBuilder::new().num_threads(Limit()).build().ok()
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
