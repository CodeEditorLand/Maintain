//! # Identity::Inventory::Class: who sets a variable the capture reads
//!
//! ## What this is
//!
//! The two kinds of environment name an inventory can declare: a value Cargo
//! sets for every build script itself, and a value that arrives from outside
//! Cargo.
//!
//! ## Why it exists
//!
//! `cargo:rerun-if-env-changed` is the mechanism for a variable a build script
//! reads from the ambient environment. Cargo's own documentation is explicit
//! that it is not the mechanism for the values Cargo provides: `TARGET`,
//! `HOST`, `PROFILE`, `OPT_LEVEL`, `DEBUG` and `CARGO_CFG_*` are set per build,
//! so a directive for one of them claims a dependency that does not exist and
//! buys a rerun Cargo already guarantees. Both classes still enter the captured
//! record - the identity must move when the target does - but only the external
//! class is watched.
//!
//! The class lives on the name rather than in a second list inside the
//! directive writer, because a second list is the drift this inventory exists
//! to remove: adding a name would then mean editing two places, and forgetting
//! one is silent.
//!
//! ## What it refuses
//!
//! - A third class: a name is either Cargo's or the caller's, and a "both"
//!   would turn the directive list into a judgement call.
//! - A default: a declared name carries a class, so there is no unclassified
//!   name to fall through to either branch.

/// Who sets an environment name the capture reads.
#[derive(
	Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub enum Enum {
	/// Cargo sets this value for every build script, per build.
	Cargo,

	/// The value arrives from outside Cargo, so a change must rerun the script.
	External,
}
