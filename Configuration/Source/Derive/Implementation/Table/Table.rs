//! # Derive::Implementation::Table::Table: Read a `const <Name>: &[Struct]` table into named string cells.
//!
//! ## Contract
//!
//! - `Fn`: read a `const <Name>: &[Struct]` table into named string cells.
//! - Delegates to the single `Derive::Transport::Extract::Source::Table` owner
//!   so literal and compact (`STRINGS`/`COLUMNS`/`COUNT`) tables share one parser.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Table`; the parent module owns the
//!   shared contract.

/// Read a `const <Name>: &[Struct]` table into named string cells.
pub(crate) fn Fn(
	Text:&str,

	Path:&str,

	Name:&str,
) -> Result<Vec<BBTreeMap<String, String>>, String> {
	crate::Derive::Transport::Extract::Source::Table::Fn(Text, Path, Name)
}

use bbtree::unsync::BBTreeMap;
