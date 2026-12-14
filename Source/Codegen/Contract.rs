//! # Codegen::Contract: one upstream operation into one Plan
//!
//! ## What this is
//!
//! The first generator that reads an upstream module, extracts one protocol
//! operation, and writes it - with the Plan's own metadata record - into a
//! database a consumer can open read-only, plus the TypeScript projection the
//! consumers import.
//!
//! ## Why it exists
//!
//! Every other generator reads the Land tree and writes a document. This one
//! reads the pinned upstream and writes knowledge, which is the round trip the
//! architecture is built to make routine: source, derivation, identity,
//! storage, projection.
//!
//! ## What it refuses
//!
//! - A discovered path: the pinned client is named, not searched for.
//! - A write during `--DryRun`: the flag skips the database and every file, so
//!   a dry run cannot create or mutate anything.
//! - A rewrite that changes nothing: an unchanged Plan and unchanged
//!   projections are reported, not rewritten.
//! - An unreported extraction: a refusal from the extractor is printed with
//!   every reason it collected.
//! - A silent write: the operation identity and its key are printed.

pub mod TypeScript;

use std::path::{Path, PathBuf};

use Knowledge::Table;

use crate::{
	Derive::IPC::{Extract, Identity, Project::Operation::Operation},
	Identity::{Digest, Profile},
	Knowledge::{Database, Export, ReadOnly, Record, Scope},
	Runtime::Error::{Enum, Result::Type},
};

/// The pinned client this generator reads.
const Source:&str = "Dependency/Microsoft/Dependency/Editor/src/vs/platform/\
                     files/common/diskFileSystemProviderClient.ts";

/// The consumer directories the generated module is placed in.
///
/// Both are ignored by their Element's `.gitignore`, so the projection is
/// generated content that a build regenerates rather than tracked source.
const Consumers:[&str; 2] = [
	"Element/Wind/Source/Service/Generated",
	"Element/Output/Source/Service/Generated",
];

/// Extract the operation and write its Plan.
///
/// Returns whether anything changed, as a **value**: `--Check` is the caller
/// that reads it, and a plain run ignores it.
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

	let Key = Identity::Fn(Profile::Enum::Declared, &Record).Text().to_string();

	let Metadata = Record::Metadata::Type {
		Schema:Record::SCHEMA.to_string(),

		Scope:Scope::Enum::Plan.Text().to_string(),

		Derivation:"Codegen::Contract".to_string(),

		Projection:"IPC".to_string(),
	};

	let MetadataBytes = serde_json::to_vec(&Metadata)
		.map_err(|Each| Enum::Refused(format!("metadata record: {Each}")))?;

	let Projection = TypeScript::Fn(&Record)
		.map_err(|Each| Enum::Refused(Each.join("; ")))?;

	let Directory = LandRoot.join("Target/Knowledge/Plan");

	let Plan = Directory.join("IPC.redb");

	let Places = Places(LandRoot, &Directory);

	let Changed = match Plan.exists() {
		true => {
			let Store = ReadOnly::Type::Open(&Plan)?;

			let OperationChanged = match Store.Read(Table::Operation, &Key)? {
				Some(Each) => Each != Bytes,

				None => true,
			};

			let MetadataChanged =
				match Store.Read(Table::Metadata, Table::MetadataKey)? {
					Some(Each) => Each != MetadataBytes,

					None => true,
				};

			let ProjectionChanged = Places.iter().any(|Each| {
				match std::fs::read_to_string(Each) {
					Ok(Text) => Text != Projection,

					Err(_) => true,
				}
			});

			OperationChanged || MetadataChanged || ProjectionChanged
		},

		false => true,
	};

	match (DryRun, Changed) {
		(true, _) => {
			println!(
				"contract\tDryRun\t{}\t{}\t{} bytes\t{} projection \
				 bytes\tchanged={}",
				Record.Identity,
				Key,
				Bytes.len(),
				Projection.len(),
				Changed
			);

			Ok(Changed)
		},

		(false, false) => {
			println!("contract	unchanged	{}	{}", Record.Identity, Key);

			Evidence(LandRoot, &Record, &Projection, "Unchanged")?;

			Ok(false)
		},

		(false, true) => {
			std::fs::create_dir_all(&Directory).map_err(Enum::IO)?;

			let Store = Database::Type::Fn(&Plan)?;

			// Incremental: this generator adds one operation per run, so it
			// cannot claim to publish a complete Plan. A caller that owns the
			// whole selection must use `Database::Replace`, which empties the
			// named tables first.
			Store.Publish(&[
				(Table::Metadata, Table::MetadataKey, MetadataBytes.as_slice()),
				(Table::Operation, Key.as_str(), Bytes.as_slice()),
			])?;

			for Each in &Places {
				match Each.parent() {
					Some(Parent) => {
						std::fs::create_dir_all(Parent).map_err(Enum::IO)?;
					},

					None => {},
				}

				std::fs::write(Each, &Projection).map_err(Enum::IO)?;
			}

			println!(
				"contract	{}	{}	{} bytes	{} projection bytes",
				Record.Identity,
				Key,
				Bytes.len(),
				Projection.len()
			);

			Evidence(LandRoot, &Record, &Projection, "Generated")?;

			Ok(true)
		},
	}
}

/// Every path the projection is written to: the evidence copy and the two
/// consumer copies.
fn Places(LandRoot:&Path, Directory:&Path) -> Vec<PathBuf> {
	let mut Places:Vec<PathBuf> = vec![Directory.join("IPCStat.ts")];

	for Each in Consumers {
		Places.push(LandRoot.join(Each).join("IPCStat.ts"));
	}

	Places
}

/// Record what this run actually produced, in the Export database.
fn Evidence(
	LandRoot:&Path,

	Each:&Operation,

	Projection:&str,

	Status:&str,
) -> Type<()> {
	let Value = Record::Receipt::Type {
		Schema:Record::RECEIPT_SCHEMA.to_string(),

		Attempt:Digest::Type::Fn(Projection.as_bytes()).Text().to_string(),

		Element:"Maintain".to_string(),

		Projection:"IPC".to_string(),

		Operation:Each.Identity.clone(),

		Artifact:"Target/Knowledge/Plan/IPCStat.ts".to_string(),

		Bytes:Projection.len() as u64,

		Status:Status.to_string(),

		Evidence:"Codegen::Contract".to_string(),
	};

	Export::Fn(LandRoot, &Value)?;

	Ok(())
}
