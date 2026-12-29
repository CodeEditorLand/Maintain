//! # Test::Format::Generated::Config: Config cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Model`, `Routes`, `Surface`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Config/Model.rs"]
pub mod Model;

#[path = "Config/Routes.rs"]
pub mod Routes;

#[path = "Config/Surface.rs"]
pub mod Surface;
