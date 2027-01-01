//! # Build::Driver::Export::Store::Absent: Whether the store is absent or unseeded (no `Composition` rows yet).

/// Whether the store is absent or unseeded (no `Composition` rows yet).
///
/// An empty `Knowledge.redb` that another process created but never seeded is
/// treated like an absent store by the build: opening its reducer cascade would
/// fail with `no Active constraint row`, so the R17 store-less path applies.
pub(crate) fn Fn(Knowledge:&std::path::Path) -> bool {

	// R17: the store is legacy-only. Unless `LAND_STORE_LEGACY=1` the build
	// treats the store path as absent and uses the generated trees instead;
	// the store stays read-only/legacy.
	if !::Generator::Fact::Legacy::Fn() {
		return true;
	}

	!Knowledge.is_file()

		|| Store::Contract::Composition::Read(Knowledge)
			.map(|Rows| Rows.is_empty())
			.unwrap_or(true)
}

use crate::Build::Driver::{
	Export::{
		Hook::{
			Build::Fn as Build,
		},
	},
};

use self::Fn as Absent;
