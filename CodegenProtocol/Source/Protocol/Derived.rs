//! # CodegenProtocol::Protocol::Derived: project the RPC row set into typed Derived::Protocol rows
//!
//! ## Contract
//!
//! - `Rows(<Source>, <Source_Digest>) -> Vec<Store::Derived::Row::DerivedRowType>`: build
//!   one typed `Kind::Protocol` row per handler (`Handler/<Surface>`), method
//!   (`Method/<Surface>`), dispatch (`Dispatch/<Surface>`) and gap
//!   (`Gap/<Surface>`) row plus one `Summary` row carrying the four table
//!   digests and counts; every row carries provenance
//!   `Maintain.Codegen.Protocol` and the derivation source digest.
//! - `MUST` project the same rows and digests the generated tables are rendered
//!   from (mechanism: one `Rows::ProtocolRows` input).
//! - Refuses nothing: the row set was validated by `Rows::Derive`; store schema
//!   validation stays in `Store::Derived::Publish`.
//!
//! ## Limits
//!
//! - Mapping only; publishing and validation live in `Store::Derived::Publish`.

/// Build the typed `Kind::Protocol` rows for the derived RPC row set.
pub fn Rows(
	Source:&super::Rows::ProtocolRows,

	Source_Digest:&str,
) -> Vec<Store::Derived::Row::DerivedRowType> {

	let mut Out:Vec<Store::Derived::Row::DerivedRowType> = Vec::new();

	for Row in &Source.Handlers {
		Out.push(Derived_Row(
			format!("Handler/{}", Row.Surface),

			vec![
				Column("Match", Text(&Row.Match)),

				Column("Provider", Text(&Row.Provider)),

				Column("RowKind", Text("Handler")),

				Column("Shape", Text(&Row.Shape)),

				Column("Side", Text(&Row.Side)),

				Column("State", Text(&Row.State)),

				Column("Surface", Text(&Row.Surface)),

				Column("Tile", Text(&Row.Tile)),
			],

			Source_Digest,
		));
	}

	for Row in &Source.Methods {
		Out.push(Derived_Row(
			format!("Method/{}", Row.Surface),

			vec![
				Column("Method", Text(&Row.Method)),

				Column("RowKind", Text("Method")),

				Column("Shape", Text(&Row.Shape)),

				Column("Side", Text(&Row.Side)),

				Column("Surface", Text(&Row.Surface)),
			],

			Source_Digest,
		));
	}

	for Row in &Source.Dispatch {
		Out.push(Derived_Row(
			format!("Dispatch/{}", Row.Surface),

			vec![
				Column("Method", Text(&Row.Method)),

				Column("RowKind", Text("Dispatch")),

				Column("Shape", Text(&Row.Shape)),

				Column("Surface", Text(&Row.Surface)),
			],

			Source_Digest,
		));
	}

	for Row in &Source.Gaps {
		Out.push(Derived_Row(
			format!("Gap/{}", Row.Surface),

			vec![
				Column("Reason", Text(&Row.Reason)),

				Column("RowKind", Text("Gap")),

				Column("Shape", Text(&Row.Shape)),

				Column("Surface", Text(&Row.Surface)),
			],

			Source_Digest,
		));
	}

	Out.push(Derived_Row(
		String::from("Summary"),

		vec![
			Column("DispatchCount", Unsigned(Source.Dispatch.len() as u64)),

			Column("DispatchDigest", Text(&Source.Digests.Dispatch)),

			Column("GapCount", Unsigned(Source.Gaps.len() as u64)),

			Column("GapDigest", Text(&Source.Digests.Gap)),

			Column("HandlerCount", Unsigned(Source.Handlers.len() as u64)),

			Column("HandlerDigest", Text(&Source.Digests.Handler)),

			Column("MethodCount", Unsigned(Source.Methods.len() as u64)),

			Column("MethodDigest", Text(&Source.Digests.Method)),

			Column("RowKind", Text("Summary")),
		],

		Source_Digest,
	));

	Out
}

fn Column(
	Name:&str,

	Value:Store::Derived::Value::DerivedValueEnum,
) -> Store::Derived::Column::DerivedColumn {

	Store::Derived::Column::DerivedColumn { Name:Name.to_string(), Value }
}

fn Text(Value:&str) -> Store::Derived::Value::DerivedValueEnum {

	Store::Derived::Value::DerivedValueEnum::Text(Value.to_string())
}

fn Unsigned(Value:u64) -> Store::Derived::Value::DerivedValueEnum {

	Store::Derived::Value::DerivedValueEnum::Unsigned(Value)
}

fn Derived_Row(
	Key:String,

	Values:Vec<Store::Derived::Column::DerivedColumn>,

	Source_Digest:&str,
) -> Store::Derived::Row::DerivedRowType {

	Store::Derived::Row::DerivedRowType {
		Kind:Store::Derived::Kind::DerivedKindEnum::Protocol,

		Key,

		Values,

		Provenance:super::Constants::Provenance.to_string(),

		Source_Digest:Source_Digest.to_string(),
	}
}
