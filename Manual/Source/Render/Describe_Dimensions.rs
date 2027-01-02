//! # Manual::Render::Describe_Dimensions: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Describe_Dimensions` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Dimensions: &Dimensions) -> String {
	format!(
		"shell `{}`, workbench `{}`, extension host `{}`, transport `{}`, compile `{}`",
		Dimensions.Shell,
		Dimensions.Workbench,
		Dimensions.ExtensionHost,
		Dimensions.Transport,
		Dimensions.Compile
	)
}


use crate::Model::{Dimensions};
