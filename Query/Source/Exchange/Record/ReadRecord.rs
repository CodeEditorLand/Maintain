//! # Query::Exchange::Record::ReadRecord: read one record back, validating it

/// Read one record back, validating that it is ours and still hashes to its
/// name.
pub(in crate::Exchange) fn Fn<T:serde::de::DeserializeOwned + Serialize>(
	Store:&Path,

	ScopeName:Scope::KnowledgeScopeEnum,

	Identity:&str,
) -> ErrorResultType<T> {

	let Path = File(Store, ScopeName.Text(), Identity)?;

	let Database = Reader::Fn::Fn(&Path, ScopeName)?;

	match Database.Metadata().Derivation.as_str() == Derivation {
		true => {},

		false => {
			return Err(Error(format!(
				"{}: foreign derivation `{}`",

				Path.display(),

				Database.Metadata().Derivation
			)));
		},
	}

	match Database.Metadata().Projection == Schema {
		true => {},

		false => {
			return Err(Error(format!(
				"{}: projection `{}` is not `{}`",

				Path.display(),

				Database.Metadata().Projection,

				Schema
			)));
		},
	}

	let Bytes = M!(Take_Some_Or(Database.Read(Receipt, Identity)?, It, {
		return Err(Error(format!(
			"{}: missing immutable record",

			Path.display()
		)));
	}));

	let Record:T = serde_json::from_slice(&Bytes).map_err(Error)?;

	match Seal(&Record)? == Identity {
		true => Ok(Record),

		false => {
			Err(Error(format!(
				"{}: record identity does not match its bytes",

				Path.display()
			)))
		},
	}
}

use std::path::Path;

use serde::Serialize;

use Tabular::Storage::Table::Structure::Record::Receipt::Const as Receipt;

use Intake::Contract::Schema::Const as Schema;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Knowledge::{Reader, Scope};

use super::{
	super::Contract::{Derivation::Const as Derivation, Error::Fn as Error},
	File::Fn as File,
	Seal::Fn as Seal,
};
