//! # CodegenIdentity::Identity::Vocabulary::Publish: publish vocabulary rows to redb
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Categories:&Facts::Categories, DryRun:bool) ->
//!   Result<bool, String>`: build the typed `Derived::IdentifierVocabulary`
//!   rows and compare them with the rows already stored in
//!   `<LandRoot>/Target/Knowledge.redb`; when `DryRun` is true, never write and
//!   answer whether the stored rows differ; when `DryRun` is false, replace the
//!   kind only when the rows differ.
//! - Refuses a store write failure as `Err(String)`. A failed or absent stored
//!   read counts as changed so the complete kind is republished; a malformed
//!   store that cannot be opened still fails the write.
//!
//! ## Limits
//!
//! - Owns only the redb publication of the vocabulary rows; the row shape and
//!   compile-time enum stay in `Render` and `Vocabulary::Emit`.

/// Publish the store-backed vocabulary rows; answer whether they changed.
pub fn Fn(
	LandRoot:&Path,

	Categories:&Facts::Categories,

	DryRun:bool,
) -> Result<bool, String> {

	let Store_Path = LandRoot.join(Facts::Store_Path);

	let New = Render::Rows(Categories);

	let Previous = match Store_Path.is_file() {
		true => {
			Store::Derived::Read::Fn(
				&Store_Path,

				Store::Derived::Kind::DerivedKindEnum::IdentifierVocabulary,
			)
			.ok()
		},

		false => None,
	};

	let Changed = Previous.as_deref() != Some(New.as_slice());

	if DryRun || !Changed {
		return Ok(Changed);
	}

	if let Some(Parent) = Store_Path.parent() {
		std::fs::create_dir_all(Parent).map_err(|Why| {
			format!(
				"create derived store directory {}: {Why}",

				Parent.display()
			)
		})?;
	}

	Store::Derived::Replace::Fn(
		&Store_Path,

		Store::Derived::Kind::DerivedKindEnum::IdentifierVocabulary,

		&New,
	)?;

	Ok(true)
}

use std::path::Path;

use super::{Facts, Render};
