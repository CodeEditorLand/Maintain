//! # Knowledge::Round::State: the hash of everything the store holds

/// The hash of everything the store holds, sorted so it is order-independent.
///
/// # Errors
///
/// Returns an error string when opening or reading the store's tables fails.
pub fn Fn(Store:&Path) -> Result<String, String> {

	if !Store.is_file() {
		return Ok(String::from("empty"));
	}

	let Store_ = M!(ReadOnly::KnowledgeReadOnly::Open(Store) |> Text)?;

	let mut Rows:BBTreeMap<String, Vec<u8>> = BBTreeMap::new();

	// An absent table and an empty table are the same answer: this store holds
	// no services. Treating absence as an error would make the first round of a
	// fresh store fail instead of settling.
	for Each in M!(Store_.Each(Service) |> Default) {
		Rows.insert(format!("service/{}", Each.0), Each.1);
	}

	for Each in M!(Store_.Each(Artefact) |> Default) {
		Rows.insert(format!("artefact/{}", Each.0), Each.1);
	}

	for Each in M!(Store_.Each(Claim) |> Default) {
		Rows.insert(format!("claim/{}", Each.0), Each.1);
	}

	// The Clock table is deliberately excluded: it records *that* a round ran,
	// so hashing it would make the state differ every round and the loop never
	// settle.

	let mut Bytes:Vec<u8> = Vec::new();

	for (Key, Value) in &Rows {
		Bytes.extend_from_slice(Key.as_bytes());

		Bytes.push(0);

		Bytes.extend_from_slice(Value);

		Bytes.push(0);
	}

	Ok(Digest::IdentityDigest::Fn(&Bytes).Text().to_string())
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use Tabular::Storage::Table::{
	Contract::Service::Service::Const as Service,
	Structure::Record::{Artefact::Const as Artefact, Claim::Const as Claim},
};

use Identity::Digest;

use ::Knowledge::ReadOnly;
