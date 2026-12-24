//! # Gate::Check::Surface::Checks: Checks category router
//!
//! ## Contract
//!
//! - Declares the `Checks` children of `Gate::Check::Surface`:
//!   `Mountain_Effect_Claims_Check`, `Track_Model_Check`, `Services_Parity`;
//!   each is read from `Surface/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Mountain_Effect_Claims_Check.rs"]
pub mod Mountain_Effect_Claims_Check;

#[path = "Track_Model_Check.rs"]
pub mod Track_Model_Check;

#[path = "Services_Parity.rs"]
pub mod Services_Parity;
