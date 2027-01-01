//! # DeriveChannel::SkyEvent::Raw: the event table with the Rust variant spelling
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Vec<Event::ProjectEventRow>>`: the `DefineSkyEvents!`
//!   table with the Rust variant spelling, for consumers that resolve a
//!   `SkyEvent::Enum::<Variant>` path in Rust source.
//! - `MUST` derive the rows from `DeriveChannel::Channel::Extract::Fn::Fn` with the
//!   `DefineSkyEvents` macro, never from a regex over the file text (mechanism:
//!   the one `Mirror::Rows::Fn` call).
//! - Refuses an unreadable or unparsable source, or an empty table, as
//!   `Enum::Manifest`.

/// The event table with the Rust variant spelling.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed or the
/// table is empty.
pub fn Fn(LandRoot:&Path) -> ErrorResultType<Vec<Event::ProjectEventRow>> {

	super::Rows::Fn(
		LandRoot,

		super::Constants::Source::Const,

		super::Constants::Macro::Const,

		"Sky event",
	)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::Channel::Project::Event;
