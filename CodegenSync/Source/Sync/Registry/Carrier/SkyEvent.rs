//! # CodegenSync::Sync::Registry::Carrier::SkyEvent: render the Sky event carrier rows
//!
//! ## Contract
//!
//! - `Fn(Rows:&[&Row::Struct]) -> String`: render one `\tVariant => "wire",`
//!   row for every `Common::IPC::Descriptor::Table::Events()` row in table
//!   order, quoting each wire through `Hosted::Code::Literal::Fn`.
//! - `MUST` keep the table order and byte shape of the checked-in carrier
//!   body.
//!
//! ## Limits
//!
//! - Renders rows only; the caller splices and stamps the carrier.

/// Render the `DefineSkyEvents!` rows from the Descriptor event rows.
pub fn Fn(Rows: &[&Row::Struct]) -> String {
	let mut Out = String::new();

	for Each in Rows {
		Out.push_str(&format!(
			"\t{} => {},\n",
			Each.Variant,
			super::Text::Literal(Each.Wire)
		));
	}

	Out
}

use Common::IPC::Descriptor::Row;
