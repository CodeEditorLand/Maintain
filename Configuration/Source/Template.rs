//! # Template: an Element's exported template, rendered by Topcoat
//!
//! ## What this is
//!
//! The context that collects the template every `Land/Element` exports
//! (`Element/<X>/Source/Template.rs`, legacy `Element/<X>/Template.rs` while
//! migrating), feeds it a model, renders it through Topcoat and writes the
//! result when the bytes differ.
//!
//! ## Why it exists
//!
//! A README index is a projection like any other: the Element owns the shape
//! of its own entry, Maintain owns the layout and the write. Putting the
//! collection in one compile-time registry means a new Element is one file
//! (`Element/<X>/Source/Template.rs`) and no hand list, and the same template
//! can render Markdown now and HTML for the site later without a second copy.
//!
//! ## What it refuses
//!
//! - A template read at run time from a string: Rust templates are compiled
//!   through `view!`, so a slot the model does not carry is a compile error.
//! - A write when the bytes already match: `Runtime::Project::Write` answers
//!   `skipped`, so a rerun is a no-op on a clean tree.
//! - A second layout: `Index` is the one layout the index targets share.
//!
//! Schema index: `Template` declares the template context of the crate.

pub mod Index;

pub mod Model;

pub mod Registry;

pub mod Render;

pub mod Run;
