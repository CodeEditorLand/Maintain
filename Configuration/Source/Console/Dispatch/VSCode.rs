//! # Console::Dispatch::VSCode: VSCode category router
//!
//! ## Contract
//!
//! - Declares the `VSCode` categories `Declarations` (capabilities, commands,
//!   conditions and services), `ChannelRows` (channels, proxies and their
//!   singletons); each category router declares its children from
//!   `VSCode/<Child>.rs`.
//! - Public re-export contract: `pub use Declarations::*;`, `pub use
//!   ChannelRows::*;` preserve every old path `VSCode::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod Declarations;

pub mod ChannelRows;

pub use Declarations::*;

pub use ChannelRows::*;
