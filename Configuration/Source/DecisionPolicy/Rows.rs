//! # DecisionPolicy::Rows: project the decision policy into typed derived rows
//!
//! ## Contract
//!
//! - `Rows(Output) -> Vec<Store::Derived::Row::Type>`: one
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
	Name:&str,

	Value:Store::Derived::Value::Enum,
) -> Store::Derived::Column::Type {
	Store::Derived::Column::Type { Name:Name.to_string(), Value }
}

/// Build the typed `Derived::DecisionPolicy` rows for the redb store.
pub fn Rows(Output:&Output) -> Vec<Store::Derived::Row::Type> {
	Output
		.Decisions
		.iter()
		.map(|(Map_Key, Row)| {
			Store::Derived::Row::Type {
				Kind:Store::Derived::Kind::Enum::DecisionPolicy,

				Key:Map_Key.clone(),

				Values:vec![
					Column(
						"Key",
						Store::Derived::Value::Enum::Text(Row.Key.clone()),
					),
					Column(
						"Kind",
						Store::Derived::Value::Enum::Text(Row.Kind.clone()),
					),
					Column(
						"Provenance",
						Store::Derived::Value::Enum::Text(
							Row.Provenance.clone(),
						),
					),
					Column(
						"Reason",
						Store::Derived::Value::Enum::Text(Row.Reason.clone()),
					),
					Column(
						"Value",
						Store::Derived::Value::Enum::Text(Row.Value.clone()),
					),
				],

				Provenance:format!(
					"{}@{}",
					super::Model::Domain,
					super::Model::Schema
				),

				Source_Digest:Output.Digest.clone(),
			}
		})
		.collect()
}

/// Publish typed DecisionPolicy rows to an explicit store path.
pub fn Publish_To(
	StorePath:&std::path::Path,

	Output:&Output,
) -> Result<usize, String> {
	let Rows = Rows(Output);

	Store::Derived::Publish::Fn(StorePath, &Rows)
}

/// Derive and publish the typed DecisionPolicy rows to `Target/Knowledge.redb`.
pub fn Publish(Root:&std::path::Path) -> Result<usize, String> {
	let Output = super::Derive::Fn(Root)?;

	Publish_To(
		&Root.join(Common::Profile::Layout::Build::StoreFile::Const),
		&Output,
	)
}

use super::Model::Output;
