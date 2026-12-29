//! # Codegen::Output::Eliminated::Stage: the codegen write stage
//!
//! ## Contract
//!
//! - `Schema index`: declares the `Contract` stage type and its
//!   `ImplApplyStage` trait impl; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Stage` declares the codegen write stage type and impl.

pub mod Contract;

mod ImplApplyStage;
