//! # Codegen::Table: one template for a generated TypeScript table
//!
//! ## Contract
//!
//! - `Render(Source:&str, Rows:&[(String, String)], Tail:&str) ->
//!   Type<String>`: read the sibling `Table.ts` skeleton, compose the rows as a
//!   TypeScript `Model::Value::Object_Spaced` wrapped in `AsConst`/`Satisfies`,
//!   and run the `Syntactic::TypeScript::Machine` `Read -> Compose -> Validate
//!   -> Render -> Diff` pass over the `export default` declaration named
//!   `default`.
//! - `Validate(Label:&str, Text:&str) -> Type<String>`: read the emitted
//!   TypeScript through the TypeScript machine (OXC parse plus declaration
//!   collisions), then type-check it through `TypeCheck::Gate` (the shared
//!   in-process tsrs session with an in-memory overlay and `--noEmit`) and
//!   return the original text unchanged when both pass.
//! - `Validate_At(Label:&str, At:&Path, Text:&str) -> Type<String>`: the
//!   path-aware form; type-checks the text as if it were written at `At` so
//!   relative imports resolve against the real target directory.
//! - `Differs(At:&Path, Bytes:&[u8]) -> Type<bool>`: report whether the inlined
//!   bytes on disk differ, treating a missing file as empty.
//! - `Write(At:&Path, Content:&str, Producer:&str) -> Type<bool>`: inline the
//!   content, write through `Hosted::File::Write_Changed` and report whether it
//!   changed.
//! - Refuses invalid TypeScript as `Enum::Manifest` and a disk read error other
//!   than `NotFound` as `Enum::IO` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not check `DryRun` or skip a write; the caller owns the dry-run
//!   decision before calling `Write`.
//! - Does not validate row names or values; it renders what it is given.
//! - `Render` parses, round-trips and type-checks through the TypeScript
//!   machine; generators still call `Validate`/`Validate_At` before writing.
//!
//! Because: `SkyEvent.ts`, `Channel.ts` and the Sky channel mirror share one
//! shape, so one template keeps the banner, spacing and tail constraint in
//! one place.

use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::Runtime::Error::{Enum, Result::Type};

/// Tracks the TypeScript template so cargo rebuilds when it changes.
const _Template_Source:&str = include_str!("Table.ts");

/// Compiled `Table.ts` template (Rest, build time).
const Template:&str =
	Compile::Template!("Configuration/Source/Codegen/Table.ts");

/// Render a TypeScript object table mirroring a Rust registry.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the TypeScript machine refuses the skeleton, a
/// collision, the rendered value or the type tail.
pub fn Render(
	Source:&str,

	Rows:&[(String, String)],

	Tail:&str,
) -> Type<String> {
	use Syntactic::TypeScript::{
		Machine,
		Model::{Type as Type_Tail, Value},
	};

	let Members:Vec<(String, Value)> = Rows
		.iter()
		.map(|(Name, Value)| (Name.clone(), Value::String(Value.clone())))
		.collect();

	let Table = Value::Satisfies(
		Box::new(Value::AsConst(Box::new(Value::Object_Spaced(Members)))),
		Type_Tail::Named(Tail.to_string()),
	);

	let Skeleton = Template.replace("__SOURCE__", Source);

	let Patches:[(String, Value); 1] = [("default".to_string(), Table)];

	Machine::Run(&Skeleton, &Patches)
		.map_err(|Each| Enum::Manifest(format!("Table: {Each}")))
}

/// Parse and type-check emitted TypeScript through the TypeScript machine and
/// return the original text unchanged when both pass.
///
/// # Errors
///
/// Returns `Enum::Manifest` naming `Label` and the parser or tsrs diagnostics
/// when the emitted TypeScript does not parse or type-check.
pub fn Validate(Label:&str, Text:&str) -> Type<String> {
	let Name:String = Label
		.chars()
		.map(|Each| {
			match Each.is_ascii_alphanumeric() || Each == '_' || Each == '-' {
				true => Each,

				false => '_',
			}
		})
		.collect();

	let Virtual = PathBuf::from("Element/Maintain/Configuration/Generated")
		.join(format!("{Name}.ts"));

	Validate_At(Label, &Virtual, Text)
}

/// Parse and type-check emitted TypeScript as if it were written at `At`.
///
/// # Errors
///
/// Returns `Enum::Manifest` naming `Label` and the parser or tsrs diagnostics
/// when the emitted TypeScript does not parse or type-check.
pub fn Validate_At(Label:&str, At:&Path, Text:&str) -> Type<String> {
	Syntactic::TypeScript::Machine::Read(Text).map_err(|Each| {
		Enum::Manifest(format!(
			"{Label}: generated TypeScript does not parse: {Each}"
		))
	})?;

	crate::TypeCheck::Gate(Label, Text, At).map_err(Enum::Manifest)?;

	Ok(Text.to_string())
}

/// Whether the bytes on disk differ from the bytes a run would write.
///
/// # Errors
///
/// Returns `Enum::IO` when the path exists but cannot be read.
pub fn Differs(At:&Path, Bytes:&[u8], Producer:&str) -> Type<bool> {
	let Existing = M!(Take_Ok(fs::read(At), Existing, Cause, {
		match Cause.kind() {
			std::io::ErrorKind::NotFound => Vec::new(),

			_ => return Err(Enum::IO(Cause)),
		}
	}));

	let Text = String::from_utf8_lossy(Bytes);

	let Final = super::Eliminated::Fn(At, &Text, Producer)?;

	Ok(Existing != Final.as_bytes())
}

/// Write one text file, and report whether it changed.
///
/// # Errors
///
/// Returns `Enum::IO` when the file cannot be written.
pub fn Write(At:&Path, Content:&str, Producer:&str) -> Type<bool> {
	let Final = super::Eliminated::Fn(At, Content, Producer)?;

	Hosted::File::WriteChanged::Fn(At, &Final)
		.map_err(|Why| Enum::IO(std::io::Error::other(Why)))
}
