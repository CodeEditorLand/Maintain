//! # Console::Dispatch::VSCode::Declarations: Declarations category router
//!
//! ## Contract
//!
//! - Declares the `Declarations` children of `Console::Dispatch::VSCode`:
//!   `Capabilities`, `Capability`, `Commands`, `Conditions`, `Services`,
//!   `Service`; each is read from `VSCode/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Capabilities.rs"]
pub mod Capabilities;

#[path = "Capability.rs"]
pub mod Capability;

#[path = "Commands.rs"]
pub mod Commands;

#[path = "Conditions.rs"]
pub mod Conditions;

#[path = "Services.rs"]
pub mod Services;

#[path = "Service.rs"]
pub mod Service;
