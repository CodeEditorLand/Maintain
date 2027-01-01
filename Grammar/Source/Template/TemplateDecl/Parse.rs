//! # Grammar::Template::TemplateDecl::Parse: parse one `Template!` declaration
//!
//! ## Contract
//!
//! - `Parse::parse`: parse `Model: <Path>, Render: <Path>`.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Template::TemplateDecl`; the parent module owns the
//!   shared contract.

impl Parse for TemplateTemplateDecl {

	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let Model = TemplatePath(Input, "Model")?;

		Input.parse::<syn::Token![,]>()?;

		let Render = TemplatePath(Input, "Render")?;

		let _ = Input.parse::<Option<syn::Token![,]>>()?;

		if !Input.is_empty() {
			return Err(
				Input.error("unexpected tokens after the Template declaration")
			);
		}

		Ok(Self { Model, Render })
	}
}

use syn::parse::{Parse, ParseStream};

use crate::Template::TemplatePath::Fn as TemplatePath;

use super::TemplateTemplateDecl;
