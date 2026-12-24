//! # Derive::Registration::Extract::Call::Record: Record one registration call.
//!
//! ## Contract
//!
//! - `Fn`: record one registration call.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Registration::Extract::Call`; the parent module owns
//!   the shared contract.

/// Record one registration call.
pub(crate) fn Fn(Each:&ast::CallExpression<'_>, Out:&mut Found, Kind:&str) {
	let Service =
		M!(Take_Some_Or(Each.arguments.first().and_then(Name), Each, return));

	let Implementation =
		M!(Take_Some_Or(Each.arguments.get(1).and_then(Name), Each, return));

	let Lifecycle = match Each.arguments.get(2).and_then(Name) {
		Some(Each) => {
			match Each.rsplit('.').next() {
				Some(Each) => Each.to_string(),

				None => return,
			}
		},

		// A `services.set` call states no lifecycle because the instance
		// already exists; a `registerSingleton` with no third argument does not
		// state one either, and conflating the two would invent a fact.
		None => {
			match Kind {
				"Collection" => "Instance".to_string(),

				_ => "Unspecified".to_string(),
			}
		},
	};

	Out.Records.push(Service::Struct {
		Implementation,

		Kind:Kind.to_string(),

		Lifecycle,

		Service,
	});
}

use oxc_ast::ast;

use crate::Derive::Registration::Extract::Call::Name::Fn as Name;
use crate::Derive::Registration::Extract::Found::Struct as Found;
use crate::Derive::Registration::Project::Service;
