//! # Codegen::Generator::Services::Check::SchemaFor: resolve a `schemas` fact reference
//!
//! ## Contract
//!
//! - `Fn(Fact:&FactRef, Schemas:&[Store::Contract::Schema::Type]) ->
//!   Result<&Store::Contract::Schema::Type, String>`: resolve a `schemas` fact
//!   reference to its schema row.
//!
//! ## Limits
//!
//! - Refuses a non-schema fact and an absent schema row.

/// Resolve a `schemas` fact reference to its schema row.
pub fn Fn<'Each>(
	Fact:&FactRef,

	Schemas:&'Each [Store::Contract::Schema::Type],
) -> Result<&'Each Store::Contract::Schema::Type, String> {

	if Fact.Table != "schemas" {
		return Err(format!("fact {} is not a schema row", Fact.ID));
	}

	Schemas.iter().find(|Each| Each.ID == Fact.ID).ok_or_else(|| {
		format!("schema {} is absent from the fact tree", Fact.ID)
	})
}

use crate::Codegen::Generator::Services::Record::FactRef::Struct as FactRef;
