//! # Generator::Projection: the shared Maintain Container-row text projection emitter
//!
//! Shared by DeriveTransport and every Maintain Container-row generator
//! (task-181).
//!
//! ## Contract
//!
//! - Rust_String/TS_String: the one string-literal escapers shared by every
//!   generated projection (SurfaceDescriptor, SurfaceGraph, Process,
//!   TypeDescriptor).
//! - TS_Container_Import: the one canonical TypeScript Container-owner import
//!   header (CreateContainer, Container, ContainerSlots, Kind, NoFacets,
//!   NoticeID).
//! - Pool: the one const string pool + packed u16 index column emitter over
//!   Container rows (STRINGS const, const u16 columns, Render_Const_Pool,
//!   Render_Const_Column).
//!
//! ## Limits
//!
//! - Rendering helpers only; row derivation and validation stay with each
//!   projection owner.

use std::collections::BTreeMap;

/// Shared Rust string literal escaping for generated projections.
pub fn Rust_String(Text: &str) -> String { format!("{:?}", Text) }

/// Shared TypeScript string literal escaping for generated projections.
pub fn TS_String(Text: &str) -> String {
	let mut Out = String::from("\"");

	for Character in Text.chars() {
		match Character {
			'\\' => Out.push_str("\\\\"),
			'"' => Out.push_str("\\\""),
			'\n' => Out.push_str("\\n"),
			'\r' => Out.push_str("\\r"),
			'\t' => Out.push_str("\\t"),
			_ => Out.push(Character),
		}
	}

	Out.push('"');

	Out
}

/// Canonical TypeScript Container-owner import header for generated
/// projections (one owner: `Common::Generated::TS_Container_Import`).
pub use Common::Generated::TS_Container_Import;

/// One const string pool and packed u16 index columns for Container-row
/// projections.
#[derive(Debug, Default)]
pub struct Pool {
	/// Interned string pool; index 0 is the empty string.
	pub Strings: Vec<String>,
	/// Ordered dedup index of interned strings.
	pub Seen: BTreeMap<String, u16>,
}

impl Pool {
	/// Builds an empty pool seeded with the absent-value index 0.
	pub fn New() -> Self {
		let mut Seen: BTreeMap<String, u16> = BTreeMap::new();
		Seen.insert(String::new(), 0);
		Self { Strings: vec![String::new()], Seen }
	}

	/// Interns one string and returns its u16 index.
	pub fn Intern(&mut self, Text: &str) -> u16 {
		if let Some(Index) = self.Seen.get(Text) {
			return *Index;
		}
		let Index = u16::try_from(self.Strings.len())
			.expect("projection string pool exceeds u16::MAX entries");
		self.Strings.push(Text.to_string());
		self.Seen.insert(Text.to_string(), Index);
		Index
	}

	/// Packs one column of string values into interned indices.
	pub fn Column(
		&mut self,
		Values: impl IntoIterator<Item = String>,
	) -> Vec<u16> {
		Values.into_iter().map(|Each| self.Intern(&Each)).collect()
	}

	/// Renders the const STRINGS pool declaration.
	pub fn Render_Const_Pool(&self) -> String {
		let mut Out = String::from("const STRINGS:&[&str] = &[\n");
		for Text in &self.Strings {
			Out.push_str(&format!("\t{},\n", Rust_String(Text)));
		}
		Out.push_str("];\n\n");
		Out
	}

	/// Renders one const u16 column declaration under the uppercase column
	/// identifier.
	pub fn Render_Const_Column(Name: &str, Indices: &[u16]) -> String {
		let mut Out = format!("const {}:&[u16] = &[\n\t", Name.to_uppercase());
		for Index in Indices {
			Out.push_str(&format!("{Index},"));
		}
		Out.push_str("\n];\n\n");
		Out
	}
}
