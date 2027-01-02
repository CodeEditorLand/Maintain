//! # CodegenServices::Services::Record::Manifest::Model::As_Container: wrap one Services manifest as a canonical Container row
//!
//! ## Contract
//!
//! - `Method`: wraps this Services manifest row as one canonical
//!   `CodegenServicesRecordManifest` Container row keyed
//!   `CodegenServicesRecordManifest:<Schema>`.
//!
//! ## Limits
//!
//! - One leaf of `CodegenServices::Services::Record::Manifest::Model`; the
//!   parent module owns the shared contract.

impl Struct {
	/// Wraps this Services manifest row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("CodegenServicesRecordManifest:{}", self.Schema),
			self.clone(),
		)
	}
}

use super::{Struct, Type};
