//! # Runtime::Pool::Blocking::Within: blocking work on at most N workers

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
pub fn Fn<Item, Out, Work>(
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

	let Runtime = M!(Let_Some(
		super::super::Capacity::Runtime::Fn(),
		Runtime,
		{
			return Err(Enum::Refused(
				"pool: tokio runtime unavailable".to_string(),
			));
		}
	));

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

use std::sync::{
	Arc,
	Mutex,
	atomic::{AtomicUsize, Ordering},
};

use crossbeam_queue::ArrayQueue;

use crate::Runtime::Error::{Enum, Result::Type};
