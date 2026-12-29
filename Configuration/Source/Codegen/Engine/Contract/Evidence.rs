//! # Codegen::Engine::Contract::Evidence: record what this run produced
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Each:&Operation, Projection:&str, Status:&str) ->
//!   Type<()>`: record what this run actually produced, in the Export database.
//!
//! ## Limits
//!
//! - Writes one receipt only; does not repair earlier receipts.

/// Record what this run actually produced, in the Export database.
pub fn Fn(
	LandRoot:&Path,

	Each:&Operation,

	Projection:&str,

	Status:&str,
) -> Type<()> {
	Export::Fn::Fn(
		LandRoot,
		&Record::Receipt::Type {
			Artifact:"Target/Knowledge/Plan/IPCStat.ts".to_string(),

			Attempt:Digest::Type::Fn(Projection.as_bytes()).Text().to_string(),

			Bytes:Projection.len() as u64,

			Element:"Maintain".to_string(),

			Evidence:"Codegen::Engine::Contract".to_string(),

			Operation:Each.Identity.clone(),

			Projection:"IPC".to_string(),

			Schema:Record::ReceiptSchema::Const.to_string(),

			Status:Status.to_string(),
		},
	)?;

	Ok(())
}

use std::path::Path;

use Identity::Digest;
use ::Derive::IPC::Project::Operation::Struct as Operation;
use crate::Knowledge::Export;
use crate::Knowledge::Record;
use ::Generator::Runtime::Error::Result::Type;
