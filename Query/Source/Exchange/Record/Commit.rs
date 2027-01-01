//! # Query::Exchange::Record::Commit: commit one immutable record under its content address

/// Commit one immutable record to its content-addressed file, revalidating it
/// if the file already exists.
pub(in crate::Exchange) fn Fn<T: Serialize + serde::de::DeserializeOwned>(
	Store: &Path,

	ScopeName: Scope::KnowledgeScopeEnum,

	Record: &T,
) -> ErrorResultType<String> {
	let Identity = Seal(Record)?;

	let Path = File(Store, ScopeName.Text(), &Identity)?;

	let Parent = M!(Take_Some_Or(Path.parent(), It, {
		return Err(Error("a record path has no parent"));
	}));

	std::fs::create_dir_all(Parent).map_err(Error)?;

	match Path.exists() {
		true => {
			let _: T = ReadRecord(Store, ScopeName, &Identity)?;

			return Ok(Identity);
		},

		false => {},
	}

	// Isolate concurrent writers. The committed database is closed before the
	// hard link publishes it, and the link is no-clobber on one filesystem.
	let Stage = loop {
		let Candidate = Parent.join(format!(
			".stage-{}-{}",
			std::process::id(),
			Serial.fetch_add(1, Ordering::Relaxed)
		));

		match std::fs::create_dir(&Candidate) {
			Ok(_) => {
				break Candidate;
			},

			Err(Cause) => {
				match Cause.kind() {
					std::io::ErrorKind::AlreadyExists => {
						continue;
					},

					_ => {
						return Err(Error(Cause));
					},
				}
			},
		}
	};

	let Temporary = Stage.join("record.redb");

	let Result = (|| -> ErrorResultType<()> {
		let Database = Database::KnowledgeDatabase::Fn(&Temporary)?;

		Database.Publish(&[
			(
				Metadata,
				MetadataKey,
				&serde_json::to_vec(&Record::Metadata::RecordMetadata {
					Derivation: Derivation.to_owned(),

					Projection: Schema.to_owned(),

					Schema: Record::Schema::Const.to_owned(),

					Scope: ScopeName.Text().to_owned(),
				})
				.map_err(Error)?,
			),
			(Receipt, &Identity, &serde_json::to_vec(Record).map_err(Error)?),
		])?;

		drop(Database);

		match std::fs::hard_link(&Temporary, &Path) {
			Ok(_) => {},

			Err(Cause) => {
				match Cause.kind() {
					std::io::ErrorKind::AlreadyExists => {
						let _: T = ReadRecord(Store, ScopeName, &Identity)?;
					},

					_ => {
						return Err(Error(Cause));
					},
				}
			},
		}

		Ok(())
	})();

	let _ = std::fs::remove_dir_all(&Stage);

	Result?;

	Ok(Identity)
}

use std::{path::Path, sync::atomic::Ordering};

use serde::Serialize;
use Tabular::Storage::Table::{
	Foundation::Identity::{
		Metadata::Const as Metadata,
		MetadataKey::Const as MetadataKey,
	},
	Structure::Record::Receipt::Const as Receipt,
};
use Intake::Contract::Schema::Const as Schema;
use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Knowledge::{Database, Record, Scope};

use super::{
	super::Contract::{Derivation::Const as Derivation, Error::Fn as Error},
	File::Fn as File,
	ReadRecord::Fn as ReadRecord,
	Seal::Fn as Seal,
	Serial::Static as Serial,
};
