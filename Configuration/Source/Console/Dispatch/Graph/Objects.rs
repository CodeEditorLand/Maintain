//! # Console::Dispatch::Graph::Objects: Objects category router
//!
//! ## Contract
//!
//! - Declares the `Objects` children of `Console::Dispatch::Graph`: `Trees`,
//!   `Tree`, `Manifests`, `Manifest`, `Subscriptions`, `Touches`; each is read
//!   from `Graph/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Trees.rs"]
pub mod Trees;

#[path = "Tree.rs"]
pub mod Tree;

#[path = "Manifests.rs"]
pub mod Manifests;

#[path = "Manifest.rs"]
pub mod Manifest;

#[path = "Subscriptions.rs"]
pub mod Subscriptions;

#[path = "Touches.rs"]
pub mod Touches;
