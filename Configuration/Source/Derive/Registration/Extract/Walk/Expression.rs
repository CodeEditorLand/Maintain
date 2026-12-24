//! # Derive::Registration::Extract::Walk::Expression: Walk one expression, recording registrations.
//!
//! ## Contract
//!
//! - `Fn`: walk one expression, recording registrations.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Registration::Extract::Walk`; the parent module owns
//!   the shared contract.

/// Walk one expression, recording registrations.
pub(crate) fn Fn(Value:&ast::Expression<'_>, Out:&mut Found) {
	match Value {
		ast::Expression::CallExpression(Each) => {
			match Callee(&Each.callee) {
				// `registerSingleton(Service, Implementation,
				// InstantiationType.X)`
				Some(Name) if Name == "registerSingleton" => {
					Out.Candidate += 1;

					Record(Each, Out, "Singleton")
				},

				// `services.set(Service, Instance)` - a collection binding,
				// which is a different edge from a singleton registration and
				// must not be folded into one.
				Some(Name) if Name == "set" => {
					match Member(&Each.callee) {
						Some(Object) if Object == "services" => {
							Out.Candidate += 1;

							Record(Each, Out, "Collection")
						},

						_ => {},
					}
				},

				_ => {},
			}
		},

		_ => {},
	}
}

use oxc_ast::ast;

use crate::Derive::Registration::Extract::Call::Callee::Fn as Callee;
use crate::Derive::Registration::Extract::Call::Member::Fn as Member;
use crate::Derive::Registration::Extract::Call::Record::Fn as Record;
use crate::Derive::Registration::Extract::Found::Struct as Found;
