//! # Build::Driver::Export::Bundle::Tier: The bundle tier the `package` and `verify` hooks read.

/// The bundle tier the `package` and `verify` hooks read.
pub(crate) fn Fn(Context:&Context) -> &'static str {

	// A generated route profile carries its Cargo compiler profile in the
	// descriptor; the shared predicate prefers it over `NODE_ENV` for a known
	// profile and keeps the name/`NODE_ENV` fallback for a custom one.
	if crate::Build::Resolution::Profile_Descriptor::Is_Release(
		&Context.Profile,

		&Context.Environment,
	) {
		"release"
	} else {
		"debug"
	}
}

use crate::Build::Driver::{
	Export::{
		Contract::Context::ContractContextRowType as Context,
		Hook::{
			Build::Fn as Build,
		},
	},
};

use self::Fn as Tier;
