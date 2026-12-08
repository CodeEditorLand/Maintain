//! # Codegen::Contract: one upstream operation into one Plan
//!
//! ## What this is
//!
//! The first generator that reads an upstream module, extracts one protocol
//! operation, and writes it - with the Plan's own metadata record - into a
//! database a consumer can open read-only.
//!
//! ## Why it exists
//!
//! Every other generator reads the Land tree and writes a document. This one
//! reads the pinned upstream and writes knowledge, which is the round trip the
//! architecture is built to make routine: source, derivation, identity,
//! storage.
//!
//! ## What it refuses
//!
//! - A discovered path: the pinned client is named, not searched for.
//! - A write during `--DryRun`: the flag skips the database entirely, so a
//!   dry run cannot create or mutate a file.
//! - An unreported extraction: a refusal from the extractor is printed with
//!   every reason it collected.
//! - A silent write: the operation identity and its key are printed.

pub mod TypeScript;

use std::path::Path;

use crate::Derive::IPC::{Extract, Identity};
use crate::Identity::Profile;
use crate::Knowledge::{Database, Record, Scope, Table};
use crate::Runtime::Error::{Enum, Result::Type};

/// The pinned client this generator reads.
const Source:&str =
	"Dependency/Microsoft/Dependency/Editor/src/vs/platform/files/common/diskFileSystemProviderClient.ts";

/// Extract the operation and write its Plan.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let File = LandRoot.join(Source);

	let Text = std::fs::read_to_string(&File).map_err(Enum::IO)?;

	let Record = Extract::Fn(&Extract::Request {
		Text:&Text,

		Path:Source,

		Constant:"LOCAL_FILE_SYSTEM_CHANNEL_NAME",

		Class:"DiskFileSystemProviderClient",

		Method:"stat",
	})
	.map_err(|Each| Enum::Refused(Each.join("; ")))?;

	let Bytes = serde_json::to_vec(&Record)
		.map_err(|Each| Enum::Refused(format!("operation record: {Each}")))?;

	let Key = Identity::Fn(Profile::Enum::Declared, &Record)
		.Text()
		.to_string();

	let Metadata = Record::Metadata::Type {
		Schema:Record::SCHEMA.to_string(),

		Scope:Scope::Enum::Plan.Text().to_string(),

		Derivation:"Codegen::Contract".to_string(),

		Projection:"IPC".to_string(),
	};

	let MetadataBytes = serde_json::to_vec(&Metadata)
		.map_err(|Each| Enum::Refused(format!("metadata record: {Each}")))?;

	let Projection =
		TypeScript::Fn(&Record).map_err(|Each| Enum::Refused(Each.join("; ")))?;

	match DryRun {
		true => {
			println!(
				"contract	DryRun	{}	{}	{} bytes	{} projection bytes",
				Record.Identity,
				Key,
				Bytes.len(),
				Projection.len()
			);

			Ok(true)
		},

		false => {
			let Directory = LandRoot.join("Target/Knowledge/Plan");

			std::fs::create_dir_all(&Directory).map_err(Enum::IO)?;

			let Store = Database::Type::Fn(&Directory.join("IPC.redb"))?;

			Store.Write(Table::Metadata, Table::MetadataKey, &MetadataBytes)?;

			Store.Write(Table::Operation, &Key, &Bytes)?;

			std::fs::write(Directory.join("IPCStat.ts"), &Projection).map_err(Enum::IO)?;

			println!(
				"contract\t{}\t{}\t{} bytes",
				Record.Identity,
				Key,
				Bytes.len()
			);

			Ok(true)
		},
	}
}
