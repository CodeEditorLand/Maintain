//! # Derive::Track::Extract::Dispatcher::Order: The `Try!`/`TryDeclining!` sequence, in source order.
//!
//! ## Contract
//!
//! - `Fn`: the `Try!`/`TryDeclining!` sequence, in source order, including a
//!   domain reached inside the generated `if` branch.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Track::Extract::Dispatcher`; the parent module owns
//!   the shared contract.

use syn::File;

use crate::Derive::Track::Extract::Dispatcher::Collect::Fn as Collect;
use crate::Derive::Track::Extract::Dispatcher::Function::Fn as Function;

/// The `Try!`/`TryDeclining!` sequence, in source order, including a domain
/// reached inside the generated `if` branch.
pub(crate) fn Fn(Source:&File) -> Result<Vec<String>, Vec<String>> {
	let Function = M!(Take_Some_Or(Function(Source, "Fn"), Each, {
		return Err(vec!["the dispatcher has no `Fn` function".to_string()]);
	}));

	let mut Names:Vec<String> = Vec::new();

	Collect(&Function.block.stmts, &mut Names)?;

	match Names.is_empty() {
		true => Err(vec!["the dispatcher has no `Try!` sequence".to_string()]),

		false => Ok(Names),
	}
}
