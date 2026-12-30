//! # CodegenEngine::Engine: the shared dispatch and contract support
//!
//! ## Contract
//!
//! - `Schema index`: declares the moved contract generator child `Contract`;
//!   owns no definition.
//! - Maintain keeps the dispatch and CLI categories (`All`, `Reconcile`, `Run`,
//!   `Verb`) under `Maintain::CodegenEngine::Engine`; the contract generator is
//!   reached through `::CodegenEngine::Engine::Contract`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Contract` owns its own contract.
//!
//! Schema index: `Engine` declares the moved codegen engine module.

pub mod Contract;
