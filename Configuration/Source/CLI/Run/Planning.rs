//! # CLI::Run::Planning: plan, receipt and replay handlers
//!
//! ## Contract
//!
//! - Declares the planning handlers: `Plan`, `Receipt`, `ReceiptFile`,
//!   `Reconcile`, `Resolve` and `Verify`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; each leaf owns one
//!   `CLI::Verb::Enum` arm.

pub mod Plan;

pub mod Receipt;

pub mod ReceiptFile;

pub mod Reconcile;

pub mod Resolve;

pub mod Verify;
