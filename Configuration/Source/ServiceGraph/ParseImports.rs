//! # ServiceGraph::ParseImports: named import bindings from one module
//!
//! ## Contract
//!
//! - `Fn(Text) -> BBTreeMap<String, ImportBinding>`: local name -> imported
//!   name and source module for every named `import { A, B as C } from "..."`.
//! - `MUST` parse through the shared OXC boundary (`ParseFile::Fn`).
//!
//! ## Limits
//!
//! - Default, namespace and type-only imports are not recorded.

/// Parse named import bindings: local -> imported name and source module.
pub fn Fn(
	Text:&str,
) -> BBTreeMap<String, crate::ServiceGraph::Model::ImportBinding> {
	crate::ServiceGraph::ParseFile::Fn(Text, "File.ts").Imports
}

use bbtree::unsync::BBTreeMap;
