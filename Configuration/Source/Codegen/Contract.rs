//! # Codegen::Contract: one upstream operation into one Plan
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: extract one pinned
//!   upstream operation, write its record and metadata into the Plan database,
//!   write the TypeScript projection, and return whether anything changed.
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
//! - Does not verify the generated TypeScript compiles; it writes the
//!   projection bytes.
//!
//! Because: this is the round trip the architecture exists to make routine:
//! source, derivation, identity, storage, projection.
//!
//! Implementation detail: `Source`, `Consumers`, `Places` and `Evidence` are
//! used by `Fn` alone.

pub mod TypeScript {
	//! # Codegen::Contract::TypeScript: the projection a consumer imports
	//!
	//! ## Contract
	//!
	//! - `Fn(Record:&Operation) -> Result<String, Vec<String>>`: render the
	//!   generated TypeScript module for one extracted operation through the
	//!   TypeScript machine, with the channel name, channel-to-route mapping
	//!   and operation facts as typed `as const` declarations.
	//! - `MUST` declare the wire prefix once, in `WirePrefix` (Land policy, not
	//!   an upstream fact).
	//! - Refuses an identity that is not `VSCode.<channel>.<method>`
	//!   (mechanism: `Parts` returns `Result<_, Vec<String>>`).
	//!
	//! ## Limits
	//!
	//! - Does not verify the generated module type-checks.
	//! - Does not write the file; `Codegen::Contract::Fn` owns placement.
	//!
	//! Because: Wind writes `localFilesystem` and `"stat"` by hand today, so a
	//! generated module makes the source the authority instead of four copies
	//! that drift.
	//!
	//! Implementation detail: `WirePrefix` and `Parts` are used by `Fn` alone.

	use Syntactic::TypeScript::Model::{Kind, Module, Patch, Section, Value};

	use crate::Derive::IPC::Project::Operation::Operation;

	/// The wire prefix Land gives the local filesystem channel.
	///
	/// This is a declared Land policy: upstream names the channel, Land decides
	/// which Mountain wire prefix carries it.
	const WirePrefix:&str = "file";

	/// Render the generated module for one operation.
	///
	/// # Errors
	///
	/// Returns every reason the operation identity could not be split into a
	/// `VSCode` channel and method.
	pub fn Fn(Record:&Operation) -> Result<String, Vec<String>> {
		let (Channel, Method) = Parts(&Record.Identity)?;

		let AwaitResult = Record.Outcome.Asynchronous;

		let Wire = format!("{WirePrefix}:{Method}");

		let mut Head = String::new();

		Head.push_str("// Source: ");

		Head.push_str(&Record.Identity);

		Head.push_str("\n\n");

		let Sections = vec![
			Section::Text(Head),
			Section::Declaration(Patch {
				Name:"LocalFileSystemChannel".to_string(),
				Value:Value::AsConst(Box::new(Value::String(
					Channel.to_string(),
				))),
				Kind:Kind::Const,
				Export:true,
				Doc:None,
				Type:None,
				Members:Vec::new(),
			}),
			Section::Declaration(Patch {
				Name:"LocalFileSystemRoute".to_string(),
				Value:Value::AsConst(Box::new(Value::Object_Compact(vec![(
					"[LocalFileSystemChannel]".to_string(),
					Value::String(WirePrefix.to_string()),
				)]))),
				Kind:Kind::Const,
				Export:true,
				Doc:None,
				Type:None,
				Members:Vec::new(),
			}),
			Section::Declaration(Patch {
				Name:"FileStat".to_string(),
				Value:Value::AsConst(Box::new(Value::Object_Compact(vec![
					(
						"Channel".to_string(),
						Value::Reference("LocalFileSystemChannel".to_string()),
					),
					("Command".to_string(), Value::String(Method.to_string())),
					("Wire".to_string(), Value::String(Wire)),
					("AwaitResult".to_string(), Value::Bool(AwaitResult)),
					("PropagateFailure".to_string(), Value::Bool(true)),
				]))),
				Kind:Kind::Const,
				Export:true,
				Doc:None,
				Type:None,
				Members:Vec::new(),
			}),
			Section::Text("\n".to_string()),
		];

		Syntactic::TypeScript::Machine::Module(&Module { Sections })
			.map_err(|Each| vec![Each])
	}

	/// The channel and method an operation identity names.
	fn Parts(Identity:&str) -> Result<(&str, &str), Vec<String>> {
		let (Prefix, Method) =
			M!(Take_Some_Or(Identity.rsplit_once('.'), Each, {
				return Err(vec![format!(
					"identity `{Identity}` has no `<channel>.<method>` shape"
				)]);
			}));

		let (Namespace, Channel) =
			M!(Take_Some_Or(Prefix.rsplit_once('.'), Each, {
				return Err(vec![format!(
					"identity `{Identity}` has no namespace before the channel"
				)]);
			}));

		match Namespace {
			"VSCode" => Ok((Channel, Method)),

			_ => {
				Err(vec![format!(
					"identity `{Identity}` is not a `VSCode` operation"
				)])
			},
		}
	}
}

use std::path::{Path, PathBuf};

use Tabular::Table;
use ::Identity::{Digest, Profile};

use crate::{
	Derive::IPC::{Extract, Identity, Project::Operation::Operation},
	Knowledge::{Database, Export, ReadOnly, Record, Scope},
	Runtime::Error::{Enum, Result::Type},
};

/// The provenance producer stamped on the contract projection.
const Producer:&str = "Maintain";

/// The pinned client this generator reads.
const Source:&str = "Dependency/Microsoft/Dependency/Editor/src/vs/platform/\
                     files/common/diskFileSystemProviderClient.ts";

/// The consumer directories the generated module is placed in.
///
/// The directory is ignored by its Element's `.gitignore`, so the projection is
/// generated content that a build regenerates rather than tracked source.
const Consumers:[&str; 1] = ["Element/Wind/Source/Service/Generated"];

/// Extract the operation and write its Plan.
///
/// Returns whether anything changed, as a **value**: `--Check` is the caller
/// that reads it, and a plain run ignores it.
///
/// # Errors
///
/// Returns `Enum::IO` when the pinned client cannot be read or a write fails,
/// and `Enum::Refused` when extraction, identity or serialisation fails.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let File = LandRoot.join(Source);

	let Text = std::fs::read_to_string(&File).map_err(Enum::IO)?;

	let Record = Extract::Fn(&Extract::Request {
		Class:"DiskFileSystemProviderClient",

		Constant:"LOCAL_FILE_SYSTEM_CHANNEL_NAME",

		Method:"stat",

		Path:Source,

		Text:&Text,
	})
	.map_err(|Each| Enum::Refused(Each.join("; ")))?;

	let Bytes = serde_json::to_vec(&Record)
		.map_err(|Each| Enum::Refused(format!("operation record: {Each}")))?;

	let Key = Identity::Fn(Profile::Enum::Declared, &Record).Text().to_string();

	let Metadata = Record::Metadata::Type {
		Derivation:"Codegen::Contract".to_string(),

		Projection:"IPC".to_string(),

		Schema:Record::Schema.to_string(),

		Scope:Scope::Enum::Plan.Text().to_string(),
	};

	let MetadataBytes = serde_json::to_vec(&Metadata)
		.map_err(|Each| Enum::Refused(format!("metadata record: {Each}")))?;

	let Projection = TypeScript::Fn(&Record)
		.map_err(|Each| Enum::Refused(Each.join("; ")))?;

	let Directory = LandRoot.join("Target/Knowledge/Plan");

	let Plan = Directory.join("IPC.redb");

	let Places = Places(LandRoot, &Directory);

	let Final:Vec<String> = Places
		.iter()
		.map(|Each| super::Eliminated::Fn(Each, &Projection, Producer))
		.collect::<Result<Vec<String>, Enum>>()?;

	let Projection = match Final.first() {
		Some(First) => First.clone(),

		None => Projection,
	};

	let Changed = match Plan.exists() {
		true => {
			let Store = ReadOnly::Type::Open(&Plan)?;

			(match Store.Read(Table::Operation, &Key)? {
				Some(Each) => Each != Bytes,

				None => true,
			}) || (match Store.Read(Table::Metadata, Table::MetadataKey)? {
				Some(Each) => Each != MetadataBytes,

				None => true,
			}) || Places.iter().zip(Final.iter()).any(|(Each, Expected)| {
				match std::fs::read_to_string(Each) {
					Ok(Text) => Text != *Expected,

					Err(_) => true,
				}
			})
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

			// Incremental: this generator adds one operation per run, so it
			// cannot claim to publish a complete Plan. A caller that owns the
			// whole selection must use `Database::Replace`, which empties the
			// named tables first.
			Database::Type::Fn(&Plan)?.Publish(&[
				(Table::Metadata, Table::MetadataKey, MetadataBytes.as_slice()),
				(Table::Operation, Key.as_str(), Bytes.as_slice()),
			])?;

			for (Each, Text) in Places.iter().zip(Final.iter()) {
				Hosted::File::WriteChanged::Fn(Each, Text)
					.map_err(|Why| Enum::IO(std::io::Error::other(Why)))?;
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

/// Every path the projection is written to: the evidence copy and the
/// consumer copy.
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
	Export::Fn(
		LandRoot,
		&Record::Receipt::Type {
			Artifact:"Target/Knowledge/Plan/IPCStat.ts".to_string(),

			Attempt:Digest::Type::Fn(Projection.as_bytes()).Text().to_string(),

			Bytes:Projection.len() as u64,

			Element:"Maintain".to_string(),

			Evidence:"Codegen::Contract".to_string(),

			Operation:Each.Identity.clone(),

			Projection:"IPC".to_string(),

			Schema:Record::ReceiptSchema.to_string(),

			Status:Status.to_string(),
		},
	)?;

	Ok(())
}
