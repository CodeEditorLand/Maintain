//! # Test::Knowledge::Sync::Helper: Helper cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Channel_Event_Bridge`, `Sky_Emits`,
//!   `Sky_Helper_And_Tuple_Emits`, `Sky_Legacy_Event_And_Helper_Provenance`,
//!   `Sky_Option_Helper_And_Suffix_Narrowing`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Helper/Channel_Event_Bridge.rs"]
pub mod Channel_Event_Bridge;

#[path = "Helper/Sky_Emits.rs"]
pub mod Sky_Emits;

#[path = "Helper/Sky_Helper_And_Tuple_Emits.rs"]
pub mod Sky_Helper_And_Tuple_Emits;

#[path = "Helper/Sky_Legacy_Event_And_Helper_Provenance.rs"]
pub mod Sky_Legacy_Event_And_Helper_Provenance;

#[path = "Helper/Sky_Option_Helper_And_Suffix_Narrowing.rs"]
pub mod Sky_Option_Helper_And_Suffix_Narrowing;
