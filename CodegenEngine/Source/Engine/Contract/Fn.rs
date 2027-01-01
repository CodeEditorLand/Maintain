//! # CodegenEngine::Engine::Contract::Fn: extract one operation and write its Plan
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: extract one pinned
//!   upstream operation, write its record and metadata into the Plan database,
//!   write the TypeScript projection through
//!   `Generator::Codegen::Engine::Emit::Write`, and return whether anything
//!   changed.
//! - `MUST` read the pinned client from `Source`, never search for it.
//! - `MUST` return `false` without rewriting the Plan or projections when the
//!   stored record, metadata and projections already match (mechanism:
//!   `Stored_Changed` comparison before any forming, and the projection
//!   comparison through the shared write stage's emit cache).
//! - `MUST` form and validate a projection only inside the shared write stage,
//!   so an unchanged output forms no `Eliminated::Fn` text and runs no tsrs
//!   gate (mechanism: `Emit::Write::Fn` and `Eliminate::Stage::Emit::Cache`).
//! - Each projection place probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Begin` with the canonical record-bytes material, renderer
//!   identity and producer before rendering; a hit whose existing projection
//!   still has its recorded SHA-256 skips the render and the write stage, and a
//!   miss renders once, writes through the one write stage and records the
//!   pre-render marker on a real run.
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
//! - All projection `Places` share one rendered text: every place is probed
//!   through `Emit::Skip::Begin` before the single shared render, then each
//!   missed place is written through `Emit::Write::Fn` in `Places` order (no
//!   parallel token or file rendering in this verb).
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
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let File =
		LandRoot.join(::DeriveChannel::SkyEvent::Constants::Source::Const);

	let Text = Hosted::Scan::File::Text(&File).map_err(RuntimeErrorEnum::IO)?;

	let Record = Extract::Fn::Fn(&Extract::Request::ExtractRequestRow {
		Class: "DiskFileSystemProviderClient",

		Constant: "LOCAL_FILE_SYSTEM_CHANNEL_NAME",

		Method: "stat",

		Path: DeriveChannel::SkyEvent::Constants::Source::Const,

		Text: Text.as_ref(),
	})
	.map_err(|Each| RuntimeErrorEnum::Refused(Each.join("; ")))?;

	let Bytes = serde_json::to_vec(&Record).map_err(|Each| {
		RuntimeErrorEnum::Refused(format!("operation record: {Each}"))
	})?;

	let Key = ::Derive::IPC::Identity::Fn(
		Profile::IdentityProfile::Declared,
		&Record,
	)
	.Text()
	.to_string();

	let Metadata = Record::Metadata::RecordMetadata {
		Derivation: "Codegen::Engine::Contract".to_string(),

		Projection: "IPC".to_string(),

		Schema: Record::Schema::Const.to_string(),

		Scope: Scope::KnowledgeScopeEnum::Plan.Text().to_string(),
	};

	let MetadataBytes = serde_json::to_vec(&Metadata).map_err(|Each| {
		RuntimeErrorEnum::Refused(format!("metadata record: {Each}"))
	})?;

	let Directory = LandRoot.join("Target/Knowledge/Plan");

	let Plan = Directory.join("IPC.redb");

	let Places = super::Places::Fn(LandRoot, &Directory);

	let Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&[
			&Hosted::Digest::Bytes::Fn(&Bytes),
		]);

	let Renderer = "Codegen::Engine::Contract::TypeScript::Fn/1";

	let Decisions: Vec<::Generator::Codegen::Engine::Emit::Skip::Decision> =
		Places
			.iter()
			.map(|Each| {
				::Generator::Codegen::Engine::Emit::Skip::Begin(
					LandRoot,
					Each,
					super::Constants::Producer::Const,
					Renderer,
					&Material,
				)
			})
			.collect();

	let Needs_Render = Decisions.iter().any(|Each| {
		matches!(
			Each,
			::Generator::Codegen::Engine::Emit::Skip::Decision::Miss(_)
		)
	});

	let Rendered =
		match Needs_Render {
			true => {
				Some(super::TypeScript::Fn::Fn(&Record).map_err(|Each| {
					RuntimeErrorEnum::Refused(Each.join("; "))
				})?)
			},

			false => None,
		};

	let Stored_Changed = match Plan.exists() {
		true => {
			let Store = ReadOnly::KnowledgeReadOnly::Open(&Plan)?;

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
			})
		},

		false => true,
	};

	if !DryRun && Stored_Changed {
		std::fs::create_dir_all(&Directory).map_err(RuntimeErrorEnum::IO)?;

		// Incremental: this generator adds one operation per run, so it
		// cannot claim to publish a complete Plan. A caller that owns the
		// whole selection must use `Database::Replace`, which empties the
		// named tables first.
		Database::KnowledgeDatabase::Fn(&Plan)?.Publish(&[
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
	}

	// Compare and write each projection through the one write stage; its
	// emit cache skips forming, validation and save on an unchanged output,
	// and its tsrs gate runs once per changed `.ts` output.
	let mut Places_Changed = false;

	for (Each, Decision) in Places.iter().zip(Decisions) {
		match Decision {
			::Generator::Codegen::Engine::Emit::Skip::Decision::Hit => {},

			::Generator::Codegen::Engine::Emit::Skip::Decision::Miss(
				Ticket,
			) => {
				let Rendered = Rendered.as_deref().ok_or_else(|| {
					RuntimeErrorEnum::Manifest(
						"contract: missing rendered projection".to_string(),
					)
				})?;

				Places_Changed |=
					::Generator::Codegen::Engine::Emit::Write::Fn(
						Each,
						Rendered,
						super::Constants::Producer::Const,
						DryRun,
						None,
					)?
					.Changed;

				Ticket.Record(DryRun);
			},
		}
	}

	let Changed = Stored_Changed || Places_Changed;

	match (DryRun, Changed) {
		(true, _) => {
			let Rendered_Bytes = match &Rendered {
				Some(Text) => Text.len(),

				None => {
					Places
						.first()
						.and_then(|Each| std::fs::metadata(Each).ok())
						.map(|Meta| Meta.len() as usize)
						.unwrap_or(0)
				},
			};

			println!(
				"contract\tDryRun\t{}\t{}\t{} bytes\t{} rendered \
				 bytes\tchanged={}",
				Record.Identity,
				Key,
				Bytes.len(),
				Rendered_Bytes,
				Changed
			);

			Ok(Changed)
		},

		(false, false) => {
			let Projection = Projection_Text(&Places)?;

			println!("contract	unchanged	{}	{}", Record.Identity, Key);

			super::Evidence::Fn(LandRoot, &Record, &Projection, "Unchanged")?;

			Ok(false)
		},

		(false, true) => {
			let Projection = Projection_Text(&Places)?;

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

/// Read the formed projection bytes the write stage left at the first place.
fn Projection_Text(Places: &[PathBuf]) -> ErrorResultType<String> {
	let First = Places.first().ok_or_else(|| {
		RuntimeErrorEnum::Manifest("contract: no projection place".to_string())
	})?;

	std::fs::read_to_string(First).map_err(RuntimeErrorEnum::IO)
}

use std::path::{Path, PathBuf};

use Tabular::Storage::Table;
use Identity::{Digest, Profile};
use ::Derive::IPC::{
	Extract,
	Project::Operation::ProjectOperationRow as Operation,
};
use ::Knowledge::{Database, Export, ReadOnly, Record, Scope};
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
