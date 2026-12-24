//! # Console::Dispatch::Action::Workflow: Workflow category router
//!
//! ## Contract
//!
//! - Declares the `Workflow` children of `Console::Dispatch::Action`:
//!   `Advance`, `Propose`, `Claim`, `Review`, `Admit_Refuse_Retire`, `Code`,
//!   `Unknown`; each is read from `Action/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Advance.rs"]
pub mod Advance;

#[path = "Propose.rs"]
pub mod Propose;

#[path = "Claim.rs"]
pub mod Claim;

#[path = "Review.rs"]
pub mod Review;

#[path = "Admit_Refuse_Retire.rs"]
pub mod Admit_Refuse_Retire;

#[path = "Code.rs"]
pub mod Code;

#[path = "Unknown.rs"]
pub mod Unknown;
