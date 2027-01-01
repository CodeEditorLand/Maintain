//! # Grammar::Template: the Element template registry expansion
//!
//! ## Contract
//!
//! - `TemplateDecl::TemplateTemplateDecl`, `TemplatePath::Fn` and `Expand::Fn`:
//!   the `Template!` declaration, its path parser and its expansion.
//!
//! ## Limits
//!
//! - One category router of `Grammar`; each leaf owns one item.

pub(crate) mod Expand;

pub(crate) mod TemplateDecl;

pub(crate) mod TemplatePath;
