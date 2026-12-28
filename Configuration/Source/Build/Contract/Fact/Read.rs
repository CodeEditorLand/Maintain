//! # Build::Contract::Fact::Read: read one typed Rest fact table from the store
//!
//! ## Contract
//!
//! - `Fn(Store, Name, From_Store)`: reads the rows through `From_Store` (the
//!   typed `Store` family reader) from the shared `Knowledge.redb` store.
//! - `MUST` never read a generated JSON table: the scanned Rest facts live only
//!   as typed redb rows (`Target/Knowledge.redb`), written by `Rest Inspect
//!   Fact` (`FactTable::Product` / `FactTable::Mine`).
//! - Refuses the store reader's error with the table name in the message
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A missing store is an error from the reader; callers that choose a default
//!   collapse it to an empty row set themselves (`|> Default`).
//! - The store must be populated before the read; `Facts::Prelude` /
//!   `Facts::Ensure::Auto` verify and regenerate it through `Rest Fact`.

/// Read one typed fact table from the shared redb store.
///
/// # Errors
///
/// Returns a message naming the table when the store reader refuses.
pub fn Fn<T>(
	Store:&Path,

	Name:&str,

	From_Store:fn(&Path) -> Result<Vec<T>, String>,
) -> Result<Vec<T>, String> {

	From_Store(Store).map_err(|Why| format!("fact table {Name}: {Why}"))
}

use std::path::Path;
