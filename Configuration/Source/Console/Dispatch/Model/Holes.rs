//! # Console::Dispatch::Model::Holes: unresolved model items: type holes, stub routes, uncompiled capabilities
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `holes`
//!   Console command: unresolved model items: type holes, stub routes,
//!   uncompiled capabilities.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Unresolved model items: type holes, stub routes, uncompiled capabilities.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	let Features: Vec<_> = Store::Contract::Feature::Read(&Path)?
		.into_iter()
		.filter(|Each| Each.Type.is_empty())
		.collect();

	let Stubs: Vec<_> = Store::Contract::Route::Read(&Path)?
		.into_iter()
		.filter(|Each| Each.State == "Stub")
		.collect();

	let Uncompiled: Vec<_> = Store::Contract::Capability::Read(&Path)?
		.into_iter()
		.filter(|Each| !Each.Compiled)
		.collect();

	println!(
		"holes: {} feature type hole(s), {} stub route(s), {} \
		 uncompiled capability(ies)",
		Features.len(),
		Stubs.len(),
		Uncompiled.len()
	);

	for Each in &Features {
		println!(
			"  feature      {} type=hole (no VSCode declaration named \
			 it)",
			Each.ID
		);
	}

	for Each in &Stubs {
		println!("  route        {} state=Stub (no handler)", Each.Command);
	}

	for Each in &Uncompiled {
		println!("  capability   {} compiled=false (no feature flag)", Each.ID);
	}

	Ok(())
}

use std::path::Path;
