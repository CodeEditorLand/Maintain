//! # Codegen::Engine::Contract::Fn: extract one operation and write its Plan
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: extract one pinned
//!   upstream operation, write its record and metadata into the Plan database,
//!   write the TypeScript projection through `Generator::Codegen::Engine::Emit::Write`,
//!   and return whether anything changed.
//! - `MUST` read the pinned client from `Source`, never search for it.
//! - `MUST` return `false` without rewriting the Plan or projections when the
//!   stored record, metadata and projections already match (mechanism:
//!   `Changed` comparison before the write arm).
//! - Refuses a dry run that writes anything: `DryRun` prints the outcome and
//!   returns before the database or file arms (mechanism: `match (DryRun,
//!   Changed)`).
//! - Refuses an extraction or identity failure (mechanism: `Enum::Refused`
//!   joining every reason the extractor collected).
//!
//! ## Limits
//!
//! - Does not publish a complete Plan; it publishes the one operation
//!   incrementally, so a caller replacing a whole selection must use
//!   `Database::Replace`.
//! - Does not rewrite unchanged files, but still records an Export receipt for
//!   the run.
//! - Does not verify the generated TypeScript beyond the shared write stage's
//!   tsrs gate.

/// Extract the operation and write its Plan.
///
/// Returns whether anything changed, as a **value**: `--Check` is the caller
/// that reads it, and a plain run ignores it.
///
/// # Errors
///
/// Returns `Enum::IO` when the pinned client cannot be read, `Enum::Manifest`
/// when a projection write fails, and `Enum::Refused` when extraction,
/// identity or serialisation fails.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let File = LandRoot.join(super::Constants::Source::Const);

	let Text = std::fs::read_to_string(&File).map_err(Enum::IO)?;

	let Record = Extract::Fn::Fn(&Extract::Request::Struct {
		Class:"DiskFileSystemProviderClient",

		Constant:"LOCAL_FILE_SYSTEM_CHANNEL_NAME",

		Method:"stat",

		Path:super::Constants::Source::Const,

		Text:&Text,
	})
	.map_err(|Each| Enum::Refused(Each.join("; ")))?;

	let Bytes = serde_json::to_vec(&Record)
		.map_err(|Each| Enum::Refused(format!("operation record: {Each}")))?;

	let Key =
		::Derive::IPC::Identity::Fn(Profile::Enum::Declared, &Record)
			.Text()
			.to_string();

	let Metadata = Record::Metadata::Type {
		Derivation:"Codegen::Engine::Contract".to_string(),

		Projection:"IPC".to_string(),

		Schema:Record::Schema::Const.to_string(),

		Scope:Scope::Enum::Plan.Text().to_string(),
	};

	let MetadataBytes = serde_json::to_vec(&Metadata)
		.map_err(|Each| Enum::Refused(format!("metadata record: {Each}")))?;

	let Rendered = super::TypeScript::Fn::Fn(&Record)
		.map_err(|Each| Enum::Refused(Each.join("; ")))?;

	let Directory = LandRoot.join("Target/Knowledge/Plan");

	let Plan = Directory.join("IPC.redb");

	let Places = super::Places::Fn(LandRoot, &Directory);

	let Projection = match Places.first() {
		Some(First) => {
			::Generator::Codegen::Output::Eliminated::Fn::Fn(
				First,
				&Rendered,
				super::Constants::Producer::Const,
			)?
		},

		None => Rendered.clone(),
	};

	let Changed = match Plan.exists() {
		true => {
			let Store = ReadOnly::Type::Open(&Plan)?;

			(match Store
				.Read(Table::Structure::Record::Operation::Const, &Key)?
			{
				Some(Each) => Each != Bytes,

				None => true,
			}) || (match Store.Read(
				Table::Foundation::Identity::Metadata::Const,
				Table::Foundation::Identity::MetadataKey::Const,
			)? {
				Some(Each) => Each != MetadataBytes,

				None => true,
			}) || Places.iter().try_fold(false, |Any, Each| {
				Ok::<bool, Enum>(
					Any || ::Generator::Codegen::Engine::Emit::Write::Fn(
						Each,
						&Rendered,
						super::Constants::Producer::Const,
						true,
						None,
					)?
					.Changed,
				)
			})?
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

			super::Evidence::Fn(LandRoot, &Record, &Projection, "Unchanged")?;

			Ok(false)
		},

		(false, true) => {
			std::fs::create_dir_all(&Directory).map_err(Enum::IO)?;

			// Incremental: this generator adds one operation per run, so it
			// cannot claim to publish a complete Plan. A caller that owns the
			// whole selection must use `Database::Replace`, which empties the
			// named tables first.
			Database::Type::Fn(&Plan)?.Publish(&[
				(
					Table::Foundation::Identity::Metadata::Const,
					Table::Foundation::Identity::MetadataKey::Const,
					MetadataBytes.as_slice(),
				),
				(
					Table::Structure::Record::Operation::Const,
					Key.as_str(),
					Bytes.as_slice(),
				),
			])?;

			for Each in &Places {
				::Generator::Codegen::Engine::Emit::Write::Fn(
					Each,
					&Rendered,
					super::Constants::Producer::Const,
					false,
					None,
				)?;
			}

			println!(
				"contract	{}	{}	{} bytes	{} projection bytes",
				Record.Identity,
				Key,
				Bytes.len(),
				Projection.len()
			);

			super::Evidence::Fn(LandRoot, &Record, &Projection, "Generated")?;

			Ok(true)
		},
	}
}

use std::path::Path;

use Tabular::Storage::Table;
use Identity::{Digest, Profile};
use ::Derive::IPC::Extract;
use ::Derive::IPC::Project::Operation::Struct as Operation;
use crate::Knowledge::Database;
use crate::Knowledge::Export;
use crate::Knowledge::ReadOnly;
use crate::Knowledge::Record;
use crate::Knowledge::Scope;
use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
