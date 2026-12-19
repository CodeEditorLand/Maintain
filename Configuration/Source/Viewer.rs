//! # Viewer: the ConsoleViewer container, projected and launched
//!
//! ## Contract
//!
//! - `Document`: renders a generated container document through Topcoat.
//! - `Publish`: projects the viewer container's files and launches the stack.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Document` owns rendering and
//!   `Publish` owns projection, build and run.
//!
//! Schema index: `Viewer` declares the viewer-container context and its two
//! children.

pub mod Document;

pub mod Publish;
