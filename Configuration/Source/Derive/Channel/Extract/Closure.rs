//! # Derive::Channel::Extract::Closure: Join emitted variants to the wire names the table states.
//!
//! ## Contract
//!
//! - `Fn`: Join emitted variants to the wire names the table states.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Channel::Extract`; the parent module owns the shared
//!   contract.

use crate::Derive::Channel::Project::{Call, Event, Route};

/// Join emitted variants to the wire names the table states.
///
/// A call whose variant the table does not state yields no route: the join is
/// the fact, and half a fact is not one.
pub fn Fn(
	Events:&[Event::Struct],

	Calls:&[Call::Struct],
) -> Vec<Route::Struct::Struct> {
	let mut Routes:Vec<Route::Struct::Struct> = Vec::new();

	for Each in Calls {
		let Wire =
			match Events.iter().find(|Value| Value.Variant == Each.Variant) {
				Some(Value) => Value.Wire.clone(),

				None => continue,
			};

		Routes.push(Route::Struct::Struct {
			Function:Each.Function.clone(),

			Variant:Each.Variant.clone(),

			Wire,
		});
	}

	Routes
}
