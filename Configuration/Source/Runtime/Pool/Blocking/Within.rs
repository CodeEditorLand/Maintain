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
/// unavailable or a worker panics. When several items fail, the first failure
/// in input order is returned after every item has settled.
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

	let Workers = Workers.max(1).min(Items.len());

	let Runtime =
		M!(Let_Some(super::super::Capacity::Runtime::Fn(), Runtime, {
			return Err(Enum::Refused(
				"pool: tokio runtime unavailable".to_string(),
			));
		}));

	let Lanes = Hosted::Execution::Handle::Handle::New([1, 1, Workers]);

	let Lane = Hosted::Execution::Lane::Enum::Background;

	Hosted::Execution::Runtime::Block_On_Owned(Runtime, async move {
		let mut Handles = Vec::with_capacity(Items.len());

		for Item in Items {
			let Work = Arc::clone(&Work);

			let Handle =
				Lanes.Submit_Blocking(Lane, move || Work(&Item)).await;

			Handles.push(Handle);
		}

		let mut Done:Vec<Out> = Vec::with_capacity(Handles.len());

		let mut Failure:Option<Enum> = None;

		for Handle in Handles {
			match Handle.await {
				Ok(Ok(Value)) => Done.push(Value),

				Ok(Err(Cause)) => {
					if Failure.is_none() {
						Failure = Some(Cause);
					}
				},

				Err(_) => {
					if Failure.is_none() {
						Failure = Some(Enum::Refused(
							"pool: a worker panicked".to_string(),
						));
					}
				},
			}
		}

		match Failure {
			Some(Cause) => Err(Cause),

			None => Ok(Done),
		}
	})
}

use std::sync::Arc;

use ::Generator::Runtime::Error::{Enum, Result::Type};
