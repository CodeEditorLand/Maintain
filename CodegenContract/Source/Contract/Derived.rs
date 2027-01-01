//! # Contract::Derived: typed CrossLanguage derived-knowledge rows and publish
//!
//! ## Contract
//!
//! - `Rows(&Output) -> Vec<Store::Derived::Row::DerivedRowType>` projects every
//!   authored cross-language contract type into one flat `Kind::CrossLanguage`
//!   row: key = type name, columns `Contract`, `Kind`, `Fields` (text list of
//!   `name:type[?][|null][=alias,...]`), `Pins` (text list of
//!   `kind|file|name|anchor`), `Doc`, `Schema`, `SourceDigest`, provenance
//!   `Maintain Codegen DTO@<Domain_Version>` and the schema source digest.
//! - `Publish_To(StorePath, &Output)` replaces the `CrossLanguage` redb table
//!   through `Store::Derived::Publish::Fn`; `Publish(Root)` derives fresh and
//!   publishes to `<Root>/Target/Knowledge.redb`.
//! - The DTO emit boundary (`CodegenDTO::Generator::DTO::Fn`) calls `Publish`
//!   after a real `Machine::Emit`; a dry run never writes the store.
//!
//! ## Limits
//!
//! - Rows are flat typed columns (no nested JSON); relation/ordering is kept in
//!   the `Fields`/`Pins` text lists and schema order is the `Rows` order.
//! - Publishing replaces the whole `CrossLanguage` kind; one producer owns it.

use std::path::Path;

use super::Model::{Field, Output, Pin, Type_Def, Type_Expr};

/// One field as a flat text entry `name:type[?][|null][=alias,...]`.
fn Field_Text(Field: &Field) -> String {
	let mut Text = format!("{}:{}", Field.Name, Type_Text(&Field.Type));

	if Field.Optional {
		Text.push('?');
	}

	if Field.Nullable {
		Text.push_str("|null");
	}

	if !Field.Alias.is_empty() {
		Text.push('=');

		Text.push_str(&Field.Alias.join(","));
	}

	Text
}

/// One pin as `kind|file|name|anchor`.
fn Pin_Text(Pin: &Pin) -> String {
	format!("{}|{}|{}|{}", Pin.Kind, Pin.File, Pin.Name, Pin.Anchor)
}

/// One wire type expression as text.
fn Type_Text(Type: &Type_Expr) -> String {
	match Type {
		Type_Expr::Primitive(Name) => Name.clone(),

		Type_Expr::Ref { Ref } => Ref.clone(),

		Type_Expr::Array { Array } => format!("{}[]", Type_Text(Array)),
	}
}

/// Project every authored contract type into a typed `CrossLanguage` row.
pub fn Rows(Output: &Output) -> Vec<Store::Derived::Row::DerivedRowType> {
	let Provenance = format!(
		"Maintain Codegen DTO@{}",
		::CodegenDTOModel::Model::Domain_Version
	);

	Output
		.Types
		.iter()
		.map(|Type: &Type_Def| {
			let Field_Entries: Vec<String> = if Type.Kind == "tuple" {
				Type.Items.iter().map(Field_Text).collect()
			} else {
				Type.Fields.iter().map(Field_Text).collect()
			};

			let Values = vec![
				Store::Derived::Column::DerivedColumn {
					Name: String::from("Contract"),

					Value: Store::Derived::Value::DerivedValueEnum::Text(
						Type.Contract.clone(),
					),
				},
				Store::Derived::Column::DerivedColumn {
					Name: String::from("Kind"),

					Value: Store::Derived::Value::DerivedValueEnum::Text(
						Type.Kind.clone(),
					),
				},
				Store::Derived::Column::DerivedColumn {
					Name: String::from("Fields"),

					Value: Store::Derived::Value::DerivedValueEnum::TextList(
						Field_Entries,
					),
				},
				Store::Derived::Column::DerivedColumn {
					Name: String::from("Pins"),

					Value: Store::Derived::Value::DerivedValueEnum::TextList(
						Type.Pins.iter().map(Pin_Text).collect(),
					),
				},
				Store::Derived::Column::DerivedColumn {
					Name: String::from("Doc"),

					Value: Store::Derived::Value::DerivedValueEnum::Text(
						Type.Doc.clone(),
					),
				},
				Store::Derived::Column::DerivedColumn {
					Name: String::from("Schema"),

					Value: Store::Derived::Value::DerivedValueEnum::Text(
						Output.Schema.clone(),
					),
				},
				Store::Derived::Column::DerivedColumn {
					Name: String::from("SourceDigest"),

					Value: Store::Derived::Value::DerivedValueEnum::Text(
						Output.Source_Digest.clone(),
					),
				},
			];

			Store::Derived::Row::DerivedRowType::From_Slots(
				Store::Derived::Kind::DerivedKindEnum::CrossLanguage,
				Type.Name.clone(),
				Values,
				Provenance.clone(),
				Output.Source_Digest.clone(),
			)
		})
		.collect()
}

/// Publish the typed CrossLanguage rows to an explicit store path.
pub fn Publish_To(StorePath: &Path, Output: &Output) -> Result<usize, String> {
	let Rows = Rows(Output);

	Store::Derived::Publish::Fn(StorePath, &Rows)
}

/// Derive the contract schema and publish its typed rows to
/// `<Root>/Target/Knowledge.redb`.
pub fn Publish(Root: &Path) -> Result<usize, String> {
	let Output = super::Derive::Fn(Root)?;

	Publish_To(
		&Root.join(Common::Profile::Layout::Build::StoreFile::Const),
		&Output,
	)
}
