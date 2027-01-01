//! # DecisionPolicy::Rows: project the decision policy into typed derived rows
//!
//! ## Contract
//!
//! - `Rows(Output) -> Vec<Store::Derived::Row::DerivedRowType>`: one
//!   `Derived::DecisionPolicy` row per decision, keyed `Kind/Key`, carrying the
//!   declared `Key`, `Kind`, `Provenance`, `Reason` and `Value` columns.
//! - `Publish_To(StorePath, Output) -> Result<usize, String>`: replace the
//!   `DecisionPolicy` kind in the derived store with those rows.
//! - `Publish(Root) -> Result<usize, String>`: derive fresh and publish the
//!   typed rows to `Target/Knowledge.redb`.
//!
//! ## Limits
//!
//! - Replaces the whole kind; no JSON artifact is written.

/// One typed column for a derived DecisionPolicy row.
fn Column(
	Name: &str,

	Value: Store::Derived::Value::DerivedValueEnum,
) -> Store::Derived::Column::DerivedColumn {

	Store::Derived::Column::DerivedColumn { Name: Name.to_string(), Value }
}

/// Build the typed `Derived::DecisionPolicy` rows for the redb store.
pub fn Rows(Output: &Output) -> Vec<Store::Derived::Row::DerivedRowType> {

	Output
		.Decisions
		.iter()
		.map(|(Map_Key, Row)| {
			Store::Derived::Row::DerivedRowType::From_Slots(
				Store::Derived::Kind::DerivedKindEnum::DecisionPolicy,

				Map_Key.clone(),

				vec![
					Column(
						"Key",

						Store::Derived::Value::DerivedValueEnum::Text(
							Row.Key.clone(),
						),
					),

					Column(
						"Kind",

						Store::Derived::Value::DerivedValueEnum::Text(
							Row.Kind.clone(),
						),
					),

					Column(
						"Provenance",

						Store::Derived::Value::DerivedValueEnum::Text(
							Row.Provenance.clone(),
						),
					),

					Column(
						"Reason",

						Store::Derived::Value::DerivedValueEnum::Text(
							Row.Reason.clone(),
						),
					),

					Column(
						"Value",

						Store::Derived::Value::DerivedValueEnum::Text(
							Row.Value.clone(),
						),
					),
				],

				format!("{}@{}", super::Model::Domain, super::Model::Schema),

				Output.Digest.clone(),
			)
		})
		.collect()
}

/// Publish typed DecisionPolicy rows to an explicit store path.
pub fn Publish_To(
	StorePath: &std::path::Path,

	Output: &Output,
) -> Result<usize, String> {

	let Rows = Rows(Output);

	Store::Derived::Publish::Fn(StorePath, &Rows)
}

/// Derive and publish the typed DecisionPolicy rows to `Target/Knowledge.redb`.
pub fn Publish(Root: &std::path::Path) -> Result<usize, String> {

	let Output = super::Derive::Fn(Root)?;

	Publish_To(
		&Root.join(Common::Profile::Layout::Build::StoreFile::Const),

		&Output,
	)
}

use super::Model::Output;
