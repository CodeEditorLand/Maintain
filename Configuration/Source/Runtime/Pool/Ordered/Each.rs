//! # Runtime::Pool::Ordered::Each: the ordered executor with a caller-owned error type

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
pub fn Fn<Item, Out, Cause, Work>(
	Items:&[Item],

	Work:Work,
) -> Result<Vec<Out>, Cause>
where
	Item: Sync,

	Out: Send,

	Cause: Send,

	Work: Fn(&Item) -> Result<Out, Cause> + Sync, {

	let Done:Vec<Result<Out, Cause>> = match Rayon::Fn() {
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

use rayon::prelude::*;

use super::super::Capacity::Rayon;
