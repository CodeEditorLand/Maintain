//! # Knowledge::Ask::Row: re-shape one store row into the CLI record
//!
//! ## Contract
//!
//! - `Fn(&Store::Runtime::Publish::Published::Struct) ->
//!   Record::Artefact::RecordArtefact`: re-shapes one store row into the record
//!   the CLI prints, setting `Round` to 0.
//!
//! ## Limits
//!
//! - Does not preserve a stored round; `Round` is always `0`.

/// Re-shape one store row into the record the CLI prints, setting `Round` to 0.
pub(in crate::Ask) fn Fn(
	Each: &Store::Runtime::Publish::Published::PublishPublished,
) -> Record::Artefact::RecordArtefact {
	Record::Artefact::RecordArtefact {
		At: Each.At.clone(),

		Digest: Each.Digest.clone(),

		Element: Each.Element.clone(),

		Kind: Each.Kind.clone(),

		Round: 0,

		Schema: Record::Artefact::Schema::Const.to_string(),

		Variant: Each.Variant.clone(),
	}
}

use ::Knowledge::Record;
