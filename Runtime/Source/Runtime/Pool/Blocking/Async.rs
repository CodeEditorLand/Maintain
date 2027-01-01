//! # Runtime::Pool::Blocking::Async: blocking work on the async runtime

/// Run blocking work over owned items on the async runtime.
///
/// The items are owned because a `spawn_blocking` task must be `'static`;
/// a caller hands over the batches it already built, not a borrowed slice.
///
/// # Errors
///
/// Returns the error from `Work`, or `Enum::Refused` when the tokio runtime is
/// unavailable or an item is not run.
pub fn Fn<Item, Out, Work>(
	Items: Vec<Item>,

	Work: Arc<Work>,
) -> ErrorResultType<Vec<Out>>
where
	Item: Send + Sync + Clone + 'static,
	Out: Send + 'static,
	Work: Fn(&Item) -> ErrorResultType<Out> + Send + Sync + 'static, {
	Within::Fn(Items, Work, Workers::Fn())
}

use std::sync::Arc;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use super::{super::Capacity::Workers, Within};
