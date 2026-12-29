//! # Codegen::Generator::Surface::Derived: project the surface row set into typed Derived::Surface rows
//!
//! ## Contract
//!
//! - `Rows(<Source>, <Source_Digest>) -> Vec<Store::Derived::Row::Type>`: build
//!   one typed `Kind::Surface` row per generated row (`Generated/<Surface>`),
//!   override row (`Override/<Surface>`) and Native handler row
//!   (`Native/<Surface>/<Index>`), plus one `Summary` row carrying the three
//!   table digests and counts; every row carries provenance
//!   `Maintain.Codegen.Surface` and the derivation source digest.
//! - `MUST` project the same rows and digests the generated tables are rendered
//!   from (mechanism: one `Rows::Struct` input).
//! - Refuses nothing: the row set was validated by `Rows::Derive`; store schema
//!   validation stays in `Store::Derived::Publish`.
//!
//! ## Limits
//!
//! - Mapping only; publishing and validation live in `Store::Derived::Publish`.

/// Build the typed `Kind::Surface` rows for the derived surface row set.
pub fn Rows(
	Source:&super::Rows::Struct,

	Source_Digest:&str,
) -> Vec<Store::Derived::Row::Type> {
	let mut Out:Vec<Store::Derived::Row::Type> = Vec::new();

	for Row in &Source.Generated {
		Out.push(Derived_Row(
			format!("Generated/{}", Row.Surface),

			vec![
				Column("Match", Text(&Row.Match)),
				Column("Provider", Text(&Row.Provider)),
				Column("RowKind", Text("Generated")),
				Column("State", Text(&Row.State)),
				Column("Surface", Text(&Row.Surface)),
				Column("Tile", Text(&Row.Tile)),
			],
			Source_Digest,
		));
	}

	for Row in &Source.Overrides {
		Out.push(Derived_Row(
			format!("Override/{}", Row.Surface),

			vec![
				Column("Match", Text(&Row.Match)),
				Column("Provider", Text(&Row.Provider)),
				Column("RowKind", Text("Override")),
				Column("State", Text(&Row.State)),
				Column("Surface", Text(&Row.Surface)),
				Column("Tile", Text(&Row.Tile)),
			],
			Source_Digest,
		));
	}

	let mut Counts:BBTreeMap<&str, usize> = BBTreeMap::new();

	for Row in &Source.Native {
		let Index = Counts.entry(Row.Surface.as_str()).or_insert(0);

		Out.push(Derived_Row(
			format!("Native/{}/{:04}", Row.Surface, *Index),

			vec![
				Column("Args", Text(&Row.Args)),
				Column("Kind", Text(&Row.Kind)),
				Column("Result", Text(&Row.Result)),
				Column("RowKind", Text("Native")),
				Column("Surface", Text(&Row.Surface)),
			],
			Source_Digest,
		));

		*Index += 1;
	}

	Out.push(Derived_Row(
		String::from("Summary"),

		vec![
			Column("GeneratedCount", Unsigned(Source.Generated.len() as u64)),
			Column("GeneratedDigest", Text(&Source.Digests.Generated)),
			Column("NativeCount", Unsigned(Source.Native.len() as u64)),
			Column("NativeDigest", Text(&Source.Digests.Native)),
			Column("OverrideCount", Unsigned(Source.Overrides.len() as u64)),
			Column("OverrideDigest", Text(&Source.Digests.Override)),
			Column("RowKind", Text("Summary")),
		],
		Source_Digest,
	));

	Out
}

fn Column(
	Name:&str,

	Value:Store::Derived::Value::Enum,
) -> Store::Derived::Column::Type {
	Store::Derived::Column::Type { Name:Name.to_string(), Value }
}

fn Text(Value:&str) -> Store::Derived::Value::Enum {
	Store::Derived::Value::Enum::Text(Value.to_string())
}

fn Unsigned(Value:u64) -> Store::Derived::Value::Enum {
	Store::Derived::Value::Enum::Unsigned(Value)
}

fn Derived_Row(
	Key:String,

	Values:Vec<Store::Derived::Column::Type>,

	Source_Digest:&str,
) -> Store::Derived::Row::Type {
	Store::Derived::Row::Type {
		Kind:Store::Derived::Kind::Enum::Surface,

		Key,

		Values,

		Provenance:super::Constants::Provenance.to_string(),

		Source_Digest:Source_Digest.to_string(),
	}
}

use bbtree::unsync::BBTreeMap;