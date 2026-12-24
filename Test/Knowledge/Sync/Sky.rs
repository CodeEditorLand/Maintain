//! # Test::Knowledge::Sync::Sky: Sky cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Sky_Const_And_Match_Emits`, `Sky_Emit_To`, `Sky_Enum_Emits`, `Sky_Join_Dedupes_Emitter_Files`, `Sky_Macro_Emits`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Sky_Const_And_Match_Emits;

pub mod Sky_Emit_To;

pub mod Sky_Enum_Emits;

pub mod Sky_Join_Dedupes_Emitter_Files;

pub mod Sky_Macro_Emits;
