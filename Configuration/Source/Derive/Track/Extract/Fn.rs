//! # Derive::Track::Extract::Fn: Read one Track dispatcher and its domain modules.
//!
//! ## Contract
//!
//! - `Fn`: Read one Track dispatcher and its domain modules.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Track::Extract`; the parent module owns the shared
//!   contract.

/// Read one Track dispatcher and its domain modules.
///
/// # Errors
///
/// Returns `Err(Vec<String>)` naming what was missing or unparseable when the
/// dispatcher or a domain leaf file cannot be read or parsed, when the
/// dispatcher lacks `Fn` or a `Try!` sequence, when a domain lacks
/// `Matches::Fn` or `CreateEffect::Fn`, or when the pool reports an error.
pub fn Fn(Root:&Path) -> Result<Vec<Domain::Struct>, Vec<String>> {
	let Dispatcher = Root.with_extension("rs");

	let Source = Read(&Dispatcher)?;

	let Order = Order(&Source)?;

	// Every domain is its own file, read and parsed on its own, so the modules
	// are read on the pool; the plan's order is restored below from the index
	// the answer is built from, because the pool keeps the input's order.
	let Base = Root.to_path_buf();

	let Done = match crate::Runtime::Pool::Ordered::Fn::Fn(
		&Order,
		|Name:&String| -> crate::Runtime::Error::Result::Type<
			Result<Domain::Struct, Vec<String>>,
		> { Ok(Module(&Base, Name)) },
	) {
		Ok(Done) => Done,

		// A pool error, if the work reports one, is carried across as a single
		// message line.
		Err(Cause) => return Err(vec![Cause.to_string()]),
	};

	let mut Domains:Vec<Domain::Struct> = Vec::with_capacity(Done.len());

	for (Index, Each) in Done.into_iter().enumerate() {
		let mut Domain = Each?;

		Domain.Order = Index as u32;

		Domains.push(Domain);
	}

	Ok(Domains)
}

use std::path::Path;

use crate::Derive::Track::Extract::Dispatcher::Order::Fn as Order;
use crate::Derive::Track::Extract::Dispatcher::Read::Fn as Read;
use crate::Derive::Track::Extract::Module::Fn as Module;
use crate::Derive::Track::Project::Domain;
