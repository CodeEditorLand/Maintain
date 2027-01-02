//! # CodegenSync::Sync::Registry::Carrier::Route: render the route carrier rows
//!
//! ## Contract
//!
//! - `Fn(Rows:&[&Row::Struct], Kind:&str) -> Type<String>`: render the tuple
//!   rows for one route kind (`Alias`, `Predicate`, `Tier`, `Swallow`,
//!   `StockChannel`, `DisabledWire` or `Pinned`) from
//!   `Common::IPC::Descriptor::Table::Routes()` in table order, quoting every
//!   string through `Hosted::Code::Literal::Fn`.
//! - `MUST` keep the table order and byte shape of each checked-in
//!   `Channel/Route/*.rs` constant array; refuse an unknown kind naming it.
//!
//! ## Limits
//!
//! - Renders rows only; the caller splices and stamps the carrier.

/// Render one route kind's rows from the Descriptor route rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when `Kind` is not one of the seven route kinds.
pub fn Fn(Rows: &[&Row::Struct], Kind: &str) -> ErrorResultType<String> {
	let Known = matches!(
		Kind,
		"Alias"
			| "Predicate"
			| "Tier"
			| "Swallow"
			| "StockChannel"
			| "DisabledWire"
			| "Pinned"
	);

	if !Known {
		return Err(RuntimeErrorEnum::Manifest(format!(
			"carrier route: unknown route kind `{Kind}`"
		)));
	}

	let mut Out = String::new();

	for Each in Rows {
		let Some(Payload) = Each.Route else {
			continue;
		};

		let Row_Text = match (Kind, Payload) {
			("Alias", Route::Alias { Channel, Prefix }) => format!(
				"\t({}, {}),\n",
				super::Text::Literal(Channel),
				super::Text::Literal(Prefix)
			),

			("Predicate", Route::Predicate { Prefix }) => format!(
				"\t({}),\n",
				super::Text::Literal(Prefix)
			),

			("Tier", Route::Tier { Prefix, Capability }) => format!(
				"\t({}, {}),\n",
				super::Text::Literal(Prefix),
				super::Text::Literal(Capability)
			),

			("Swallow", Route::Swallow { Channel, Kind: Route_Kind, Owner }) => format!(
				"\t({}, {}, {}),\n",
				super::Text::Literal(Channel),
				super::Text::Literal(Route_Kind),
				super::Text::Literal(Owner)
			),

			("StockChannel", Route::StockChannel { Channel, Reason }) => format!(
				"\t({}, {}),\n",
				super::Text::Literal(Channel),
				super::Text::Literal(Reason)
			),

			("DisabledWire", Route::DisabledWire { Wire, Reason }) => format!(
				"\t({}, {}),\n",
				super::Text::Literal(Wire),
				super::Text::Literal(Reason)
			),

			("Pinned", Route::Pinned { Prefix }) => format!(
				"\t({}),\n",
				super::Text::Literal(Prefix)
			),

			_ => continue,
		};

		Out.push_str(&Row_Text);
	}

	Ok(Out)
}

use ::Generator::Runtime::Error::{
	Result::ErrorResultType, RuntimeErrorEnum,
};

use Common::IPC::Descriptor::Route;
