//! # Render: shared real-template filling for generated projections
//!
//! ## Contract
//!
//! - `Template::Fill(Text, Values) -> String`: replace every
//!   `__LAND_TEMPLATE_<Name>__` slot in a real template asset in one pass;
//!   inserted values are never rescanned (mechanism: single left-to-right
//!   scan).
//! - `MUST` keep an unknown slot verbatim so a missing value stays visible in
//!   the rendered artifact instead of being silently dropped.
//!
//! ## Limits
//!
//! - Build-time text projection only: no evaluation, no escaping and no
//!   runtime use. Row values are already rendered by the owning Render family.

pub mod Template;
