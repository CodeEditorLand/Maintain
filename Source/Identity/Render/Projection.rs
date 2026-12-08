//! # Identity::Render::Projection: the closed set of ways to say one identity
//!
//! ## What this is
//!
//! Five renderings, each named for the consumer it serves: the minimal address,
//! the console version string, the qualified build address, the filesystem name
//! and the machine-readable envelope.
//!
//! ## Why it exists
//!
//! A closed set is what keeps a projection a projection. A caller that can name
//! one of five renderings cannot invent a sixth spelling in a shell script, and
//! adding one is a variant the compiler makes every `match` answer for.
//!
//! ## What it refuses
//!
//! - A variant per consumer: `Json` serves every machine reader, because a
//!   consumer that wants a different shape wants a different *record*, not a
//!   different rendering of this one.
//! - A human-readable variant: prose belongs to a verb that prints a report,
//!   not to an identity, which has no words of its own.
//! - A date or a channel in any variant: neither is part of an identity.
//! - A variant that takes the axes it does not use: the two that need an
//!   `Address` carry it, and the three that do not cannot see one.

use super::Address;

/// One rendering of one identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {
	/// `<product>/<short key>`.
	Minimal,

	/// `<version>+Build.<short key>` - the string a CLI prints after its name.
	Version,

	/// The record and its full key, one compact JSON object.
	Json,

	/// `<product>/<form>/<edition>/<evaluation>/<version>/<target>/<role>/
	/// <short key>`.
	Qualified(Address::Struct),

	/// The qualified address joined with hyphens, for a filename.
	Filesystem(Address::Struct),
}
