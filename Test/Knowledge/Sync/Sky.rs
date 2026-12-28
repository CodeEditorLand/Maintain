//! # Test::Knowledge::Sync::Sky: Sky cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Sky_Const_And_Match_Emits`, `Sky_Emit_To`,
//!   `Sky_Enum_Emits`, `Sky_Expression_Macro_Emits`,
//!   `Sky_Join_Dedupes_Emitter_Files`, `Sky_Macro_Emits`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Sky/Sky_Const_And_Match_Emits.rs"]
pub mod Sky_Const_And_Match_Emits;

#[path = "Sky/Sky_Emit_To.rs"]
pub mod Sky_Emit_To;

#[path = "Sky/Sky_Enum_Emits.rs"]
pub mod Sky_Enum_Emits;

#[path = "Sky/Sky_Expression_Macro_Emits.rs"]
pub mod Sky_Expression_Macro_Emits;

#[path = "Sky/Sky_Join_Dedupes_Emitter_Files.rs"]
pub mod Sky_Join_Dedupes_Emitter_Files;

#[path = "Sky/Sky_Macro_Emits.rs"]
pub mod Sky_Macro_Emits;
