//! # Runtime::Pool::Ordered::Fn: run CPU or file work over every item, preserving the input order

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
	let Done:Vec<Type<Out>> = match Rayon::Fn() {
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

use rayon::prelude::*;

use ::Generator::Runtime::Error::Result::Type;
use super::super::Capacity::Rayon;
