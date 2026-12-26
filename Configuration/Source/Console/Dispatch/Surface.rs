//! # Console::Dispatch::Surface: Surface category router
//!
//! ## Contract
//!
//! - Declares the `Surface` categories `Runtime` (exits, terminal, errors, IPC
//!   and env), `Presentation` (position, boundary, inventory, notice and
//!   chain); each category router declares its children from
//!   `Surface/<Child>.rs`.
//! - Public re-export contract: `pub use Runtime::*;`, `pub use
//!   Presentation::*;` preserve every old path `Surface::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod Runtime;

pub mod Presentation;

pub use Runtime::*;

pub use Presentation::*;
