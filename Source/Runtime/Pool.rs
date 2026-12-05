//! # Runtime::Pool: the bounded work queue every parallel pass shares
//!
//! ## What this is
//!
//! One work queue: a slice, a closure, and a fixed set of workers that take
//! the next index until the slice is spent.
//!
//! ## Why it exists
//!
//! The tree passes are thousands of independent files and batches. Running
//! them one at a time leaves every core but one idle, and a pool per pass
//! would oversubscribe the machine. One queue, sized once from the machine,
//! is the shape every pass reuses.
//!
//! The unit of work is the batch a program already receives, or the file a
//! native pass already reads. Nothing here knows what a formatter is: a
//! caller hands over the items and the closure, and the result keeps the
//! input's order.
//!
//! ## What it refuses
//!
//! - A thread per item: the workers are bounded, the items are not.
//! - An unordered result: the output keeps the input's order, so a parallel
//!   pass and a sequential one print the same report.
//! - A lost failure: the first error stops new work and is returned after the
//!   workers join, rather than being folded into the successes.
//! - An unbounded default: `Limit` reads `MAINTAIN_WORKERS`, else the machine's
//!   parallelism, else one.
//!
//! Implementation detail: `Limit` and `Machine` are the queue's own, used
//! only by `Fn`.

use std::sync::{
	Mutex,
	atomic::{AtomicUsize, Ordering},
};

use crate::Runtime::Error::{Enum, Result::Type};

/// Run `Work` over every item, preserving the input order.
pub fn Fn<Item, Out, Work>(Items:&[Item], Work:Work) -> Type<Vec<Out>>
where
	Item: Sync,
	Out: Send,
	Work: Fn(&Item) -> Type<Out> + Sync, {
	if Items.is_empty() {
		return Ok(Vec::new());
	}

	let Workers = Limit().min(Items.len());

	let Next = AtomicUsize::new(0);

	let Failure:Mutex<Option<Enum>> = Mutex::new(None);

	let Slots:Vec<Mutex<Option<Out>>> =
		(0..Items.len()).map(|_| Mutex::new(None)).collect();

	std::thread::scope(|Scope| {
		for _ in 0..Workers {
			Scope.spawn(|| {
				loop {
					let Index = Next.fetch_add(1, Ordering::Relaxed);

					if Index >= Items.len() {
						break;
					}

					match Failure.lock() {
						Ok(Guard) => {
							if Guard.is_some() {
								break;
							}
						},

						Err(_) => break,
					}

					match Work(&Items[Index]) {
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
						},
					}

					let Stop = match Failure.lock() {
						Ok(Guard) => Guard.is_some(),

						Err(_) => true,
					};

					if Stop {
						break;
					}
				}
			});
		}
	});

	let Cause = match Failure.into_inner() {
		Ok(Cause) => Cause,

		Err(_) => None,
	};

	if let Some(Cause) = Cause {
		return Err(Cause);
	}

	let mut Done:Vec<Out> = Vec::with_capacity(Items.len());

	for Slot in Slots {
		match Slot.into_inner() {
			Ok(Some(Value)) => Done.push(Value),

			Ok(None) => {
				return Err(Enum::Refused(
					"pool: an item was not run".to_string(),
				));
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
