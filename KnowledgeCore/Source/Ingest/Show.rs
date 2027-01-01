//! # Knowledge::Ingest::Show: what the store holds

/// What the store holds: the record count and the keys, sorted.
///
/// # Errors
///
/// Returns a message when the store is absent or cannot be opened or read.
pub fn Fn(Store: &Path) -> Result<(usize, Vec<String>), String> {
	M!(Guard(Store.is_file(), format!("store absent: `{}`", Store.display())));

	let Store_ = M!(ReadOnly::KnowledgeReadOnly::Open(Store) |> Text)?;

	let Rows = M!(Store_.Each(Service) |> Text)?;

	let mut Keys: Vec<String> = Rows.into_iter().map(|(Key, _)| Key).collect();

	Keys.sort();

	let Count = Keys.len();

	Ok((Count, Keys))
}

use std::path::Path;

use Tabular::Storage::Table::Contract::Service::Service::Const as Service;
use ::Knowledge::ReadOnly;
