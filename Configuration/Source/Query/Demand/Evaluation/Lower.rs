//! # Query::Demand::Evaluation::Lower: lower one pinned source into a behavioral projection

/// Lower one pinned source into a behavioral projection.
#[salsa::tracked]
pub(in crate::Query::Demand) fn Fn(
	Database:&dyn Store::Inventory::Query::Database::Trait::Trait,

	Input:SourceInput,
) -> String {

	let Text = Input.Text(Database);

	let Locator = Input.Locator(Database);

	let Revision = Input.Revision(Database);

	let Symbol = Input.Symbol(Database);

	match Parse::Fn::Fn(&Text, &Locator, NoImports) {
		Ok(_) => {},

		Err(Cause) => {
			return Refused(Cause.join("; "));
		},
	}

	let Projection =
		match Extract::Projection::Fn::Fn(&Extract::Contract::Request::Struct {
			Known:&[],

			Path:&Locator,

			Revision:&Revision,

			Text:&Text,

			Type:&Symbol,
		}) {
			Ok(It) => It,

			Err(Cause) => {
				return Refused(Cause.join("; "));
			},
		};

	// `Extract::Projection::Fn::Fn` stamps the projection's own fingerprint, so
	// there is no
	// second hashing pass here: one kernel, one identity.
	M!(Take_Ok_Or(
		serde_json::to_string(&Lowered::Projection(Projection)),

		It,

		Cause,

		Refused(Cause.to_string())
	))
}

use crate::Derive::Editor::{Extract, Parse};

use super::{
	Lowered::Enum as Lowered,
	NoImports::Struct as NoImports,
	Refused::Fn as Refused,
	SourceInput::Struct as SourceInput,
};
