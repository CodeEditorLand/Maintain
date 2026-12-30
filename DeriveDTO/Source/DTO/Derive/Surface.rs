//! # DeriveDTO::DTO::Derive::Surface: the DTO surface derivation
//!
//! ## Contract
//!
//! - `Schema index`: declares `Common_Target`, `Fn`, `Mountain_Item`,
//!   `Mountain_Sites`, `Root_Of`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Surface/Common_Target.rs"]
pub mod Common_Target;

#[path = "Surface/Fn.rs"]
pub mod Fn;

#[path = "Surface/Mountain_Item.rs"]
pub mod Mountain_Item;

#[path = "Surface/Mountain_Sites.rs"]
pub mod Mountain_Sites;

#[path = "Surface/Root_Of.rs"]
pub mod Root_Of;
