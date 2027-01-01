//! # Boundary::Contract::Owner: the owner of maintenance acts
//!
//! ## Contract
//!
//! - `Const:&str`: `"Maintain"` - one owner for maintenance acts.
//!
//! ## Limits
//!
//! - A constant; `Report::Summary::Detail` prints it.

/// The owner of maintenance acts.
pub const Const: &str = "Maintain";
