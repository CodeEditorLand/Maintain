//! # CodegenServices::Services::Registry::RenderRust: render the Common Rust registry
//!
//! ## Contract
//!
//! - `Fn(Rows:&[Row]) -> String`: render one deterministic Rust module with the
//!   `ServiceIdentifier` enum, its `Key`/`ServiceID`/`FromKey` lookups, the
//!   `Registry` table and `Lookup`.
//! - Deterministic: the same rows yield identical text; no timestamps.
//! - The rows are packed once into one shared string pool and five `u16`
//!   columns (including the key-sorted `ORDER` index); `ServiceIdentifier::All`
//!   and the `const fn` `Build_Registry` decode them, so no per-row struct
//!   literal or match arm repeats a string, and `FromKey`/`Lookup` binary-search
//!   `ORDER` instead of scanning the table.
//! - Emits no file-level `use` block: the module needs no imports.
//!
//! ## Limits
//!
//! - Does not write the module; `Run::Fn` owns the write through
//!   `Generator::Codegen::Engine::Emit::Write`, which stamps the provenance banner.
//!

/// One row of the typed service registry: the `__CEL_SERVICES__` bag key and its Rest fact identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
	/// The exact `__CEL_SERVICES__` bag key.
	pub Key:&'static str,

	/// The generated Rust identifier for the key.
	pub Identifier:ServiceIdentifier,

	/// The Rest `services` fact ID behind the key, or an empty string for an authored key.
	pub ServiceID:&'static str,

	/// The upstream service symbol, or an empty string for an authored key.
	pub Symbol:&'static str,

	/// The tree-relative module declaring the service, or an empty string for an authored key.
	pub Module:&'static str,
}

/// Generated service identifiers: one variant per `__CEL_SERVICES__` bag key, in manifest order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ServiceIdentifier {

/// Render the typed service registry as Rust.
pub fn Fn(Rows:&[Row]) -> String {
	let mut Out = String::new();

	Out.push_str(
		r#"//! # ServiceRegistry: generated typed service identifiers and lookup table for the workbench service bag
//!
//! Projected from `CodegenServices::Services::Record::Manifest` by `Maintain Codegen Services`;
//! consume through `Common::Generated::ServiceRegistry`. Do not edit by hand.
//
/// One row of the typed service registry: the `__CEL_SERVICES__` bag key and its Rest fact identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
	/// The exact `__CEL_SERVICES__` bag key.
	pub Key:&'static str,

	/// The generated Rust identifier for the key.
	pub Identifier:ServiceIdentifier,

	/// The Rest `services` fact ID behind the key, or an empty string for an authored key.
	pub ServiceID:&'static str,

	/// The upstream service symbol, or an empty string for an authored key.
	pub Symbol:&'static str,

	/// The tree-relative module declaring the service, or an empty string for an authored key.
	pub Module:&'static str,
}
//
/// Generated service identifiers: one variant per `__CEL_SERVICES__` bag key, in manifest order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ServiceIdentifier {
"#,
	);

	for Row in Rows {
		let _ = write!(
			Out,
			"	/// `{}` from the services manifest.
	{},
",
			Row.Key, Row.Identifier
		);
	}

	Out.push_str("}

/// Every generated identifier in manifest order.
const IDENTIFIERS:&[ServiceIdentifier] = &[
");

	for Row in Rows {
		let _ = write!(Out, "	ServiceIdentifier::{},
", Row.Identifier);
	}

	Out.push_str("];

");

	Out.push_str(
		r#"impl ServiceIdentifier {
	/// Every generated identifier, in manifest order.
	pub const All:&[ServiceIdentifier] = IDENTIFIERS;

	/// The exact `__CEL_SERVICES__` bag key for this identifier.
	pub const fn Key(self) -> &'static str {
		STRINGS[KEY[self as usize] as usize]
	}
//
	/// The Rest `services` fact ID behind this identifier, or an empty string for an authored key.
	pub const fn ServiceID(self) -> &'static str {
		STRINGS[SERVICE_ID[self as usize] as usize]
	}
//
	/// Resolve a `__CEL_SERVICES__` bag key to its typed identifier; `None` for an unknown key.
	pub fn FromKey(Key:&str) -> Option<ServiceIdentifier> {
		let mut Low = 0usize;
		let mut High = ORDER.len();
		while Low < High {
			let Middle = (Low + High) / 2;
			let Index = ORDER[Middle] as usize;
			let Current = Text(STRINGS, KEY, Index);
			if Current == Key {
				return Some(IDENTIFIERS[Index]);
			}
			if Current < Key {
				Low = Middle + 1;
			} else {
				High = Middle;
			}
		}
		None
	}
}

const fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {
	Pool[Column[Index] as usize]
}

"#,
	);

	let mut Pool:Vec<&str> = Vec::new();

	let mut Keys:Vec<u16> = Vec::new();

	let mut ServiceIDs:Vec<u16> = Vec::new();

	let mut Symbols:Vec<u16> = Vec::new();

	let mut Modules:Vec<u16> = Vec::new();

	for Row in Rows {
		Keys.push(Intern(&mut Pool, &Row.Key));

		ServiceIDs.push(Intern(&mut Pool, &Row.ServiceID));

		Symbols.push(Intern(&mut Pool, &Row.Symbol));

		Modules.push(Intern(&mut Pool, &Row.Module));
	}

	let mut Order:Vec<u16> = (0..Rows.len() as u16).collect();

	Order.sort_by(|Left, Right| {
		Rows[*Left as usize].Key.cmp(&Rows[*Right as usize].Key)
	});

	Out.push_str(
		"/// Shared service string pool.
const STRINGS:&[&'static str] = &[
",
	);

	for Value in &Pool {
		let _ = write!(Out, "	{:?},
", Value);
	}

	Out.push_str("];

");

	for (Name, Values) in [
		("KEY", &Keys),
		("SERVICE_ID", &ServiceIDs),
		("SYMBOL", &Symbols),
		("MODULE", &Modules),
		("ORDER", &Order),
	] {
		let _ = write!(
			Out,
			"/// Packed column {Name} in row order.
const {Name}:&[u16] = &[
"
		);

		for Chunk in Values.chunks(16) {
			let Line:Vec<String> =
				Chunk.iter().map(|Each| Each.to_string()).collect();

			let _ = write!(Out, "	{},
", Line.join(", "));
		}

		Out.push_str("];

");
	}

	let Count = Rows.len();

	let First = Rows
		.first()
		.map(|Row| Row.Identifier.as_str())
		.unwrap_or("Notification");

	let _ = write!(
		Out,
		"const fn Build_Registry() -> [Entry; {}] {{
	let mut Rows:[Entry; {}] = [Entry {{
		Key:"",
		Identifier:ServiceIdentifier::{},
		ServiceID:"",
		Symbol:"",
		Module:"",
	}}; {}];

	let mut Index = 0usize;

	while Index < {} {{
		Rows[Index] = Entry {{
			Key:Text(STRINGS, KEY, Index),
			Identifier:IDENTIFIERS[Index],
			ServiceID:Text(STRINGS, SERVICE_ID, Index),
			Symbol:Text(STRINGS, SYMBOL, Index),
			Module:Text(STRINGS, MODULE, Index),
		}};

		Index += 1;
	}}

	Rows
}}

",
		Count, Count, First, Count, Count
	);

	Out.push_str(
	r#"/// Every generated service row, in manifest order.
pub const Registry:&[Entry] = &Build_Registry();
//
/// Look up one service row by its exact `__CEL_SERVICES__` bag key; `None` for an unknown key.
pub fn Lookup(Key:&str) -> Option<&'static Entry> {
	let mut Low = 0usize;
	let mut High = ORDER.len();
	while Low < High {
		let Middle = (Low + High) / 2;
		let Index = ORDER[Middle] as usize;
		let Current = Registry[Index].Key;
		if Current == Key {
			return Some(&Registry[Index]);
		}
		if Current < Key {
			Low = Middle + 1;
		} else {
			High = Middle;
		}
	}
	None
}
"#,
	);

	Out
}

/// Intern one string into the shared pool and return its `u16` index.
fn Intern<'a>(Pool:&mut Vec<&'a str>, Value:&'a str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| *Each == Value) {
		return Index as u16;
	}

	Pool.push(Value);

	(Pool.len() - 1) as u16
}

/// Validates one Entry row: Key is required.
pub fn Validate_Entry(Body:&Entry) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from("CodegenServicesEntry: Key is required"));
	}

	Ok(())
}

// Canonical CodegenServicesEntry Container kind (`Body = Entry`).
Carrier::Define_Container_Kind!(
	EntryKind,
	"CodegenServicesEntry",
	Entry,
	Columns = ["Key", "Identifier", "ServiceID", "Symbol", "Module"],
	Validate = Validate_Entry
);
/// Canonical Container row for one Entry.
pub type EntryContainer = Carrier::Row<EntryKind>;

impl Entry {
	/// Wraps this Entry row as one canonical Container row.
	pub fn As_Container(&self) -> EntryContainer {
		EntryContainer::From_Body(format!("CodegenServicesEntry:{}", self.Key), self.clone())
	}
}

use std::fmt::Write as _;

use super::Row::RegistryRowRow as Row;