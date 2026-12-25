//! # Console::Dispatch::Surface::Presentation: Presentation category router
//!
//! ## Contract
//!
//! - Declares the `Presentation` children of `Console::Dispatch::Surface`:
//!   `Position`, `Boundary`, `Inventory`, `Notice`, `Chain`; each is read from
//!   `Surface/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Position.rs"]
pub mod Position;

#[path = "Boundary.rs"]
pub mod Boundary;

#[path = "Inventory.rs"]
pub mod Inventory;

#[path = "Notice.rs"]
pub mod Notice;

#[path = "Chain.rs"]
pub mod Chain;
