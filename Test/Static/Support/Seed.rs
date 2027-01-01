//! # Test::Static::Support::Seed: Write the default capability, composition, selection and route rows and one unclaimed mined motif.

/// Write the default capability, composition, selection and route rows and one
/// unclaimed mined motif.
pub(crate) fn Fn(Store: &Path) {
	Tabular::Storage::Open::Access::Write::Fn(Store)
		.expect("creates the scratch store");

	Store::Contract::Capability::Write(
		Store,
		&Store::Contract::Capability::Defaults(),
	)
	.expect("capabilities");

	Store::Contract::Composition::Write(
		Store,
		&Store::Contract::Composition::Defaults(),
	)
	.expect("compositions");

	Store::Contract::Selection::Write(
		Store,
		&Store::Contract::Selection::Defaults(),
	)
	.expect("selections");

	Store::Contract::Route::Write(Store, &Store::Contract::Route::Defaults())
		.expect("routes");

	Store::Knowledge::Mined::Write(
		Store,
		&[Store::Knowledge::Mined::Type {
			Claimed: false,

			Count: 5,

			Modules: 2,

			Motif: String::from("registerFoo"),

			Sample: String::from("vs/example.ts:1"),
		}],
	)
	.expect("mined");
}

use std::path::Path;
