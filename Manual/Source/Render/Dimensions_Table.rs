//! # Manual::Render::Dimensions_Table: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Dimensions_Table` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Dimensions: &Dimensions) -> Vec<String> {
	Table(
		&["Dimension", "Value"],
		vec![
			vec![String::from("Shell"), Code(&Dimensions.Shell)],
			vec![String::from("Workbench"), Code(&Dimensions.Workbench)],
			vec![
				String::from("Extension host"),
				Code(&Dimensions.ExtensionHost),
			],
			vec![String::from("Transport"), Code(&Dimensions.Transport)],
			vec![String::from("Compile"), Code(&Dimensions.Compile)],
		],
	)
}


use crate::Model::{Dimensions};

use super::Table::Fn as Table;
use super::Code::Fn as Code;
