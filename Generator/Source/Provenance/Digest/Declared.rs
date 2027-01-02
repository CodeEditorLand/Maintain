//! # Provenance::Digest::Declared: declared input/output classification, cleaning and digest rows
//!
//! ## Contract
//!
//! - `Clean::Fn` is the one canonical declared-input path cleaner; `Pathish::Fn`,
//!   `Symbolic::Fn` and `Missing::Fn` are the shared row shapes/helper.
//! - `Vocabulary` is the Maintain ledger policy adapter implementing
//!   `Hosted::Certificate::Declared::Vocabulary`.
//! - `Input::Fn`, `Inputs::Fn`, `Input_With::Fn`, `Output::Fn` and
//!   `Output_With::Fn` are thin views over
//!   `Hosted::Certificate::Declared::{Input, Inputs, Output}` with the Maintain
//!   `Vocabulary` and `Derived_Resolver`; `Inputs_Digest::Fn`, `Outputs::Fn` and
//!   `Outputs_Current::Fn` are the stage-cache declared input/output identities
//!   (`Outputs_Current` delegates to `Hosted::Certificate::Output_State::Check`).
//!
//! ## Limits
//!
//! - In-memory projection only; derived snapshots are opened per call unless
//!   passed in, and section codecs stay with `Section`.

#[path = "Declared/Vocabulary.rs"]
mod Vocabulary_Impl;

pub use Vocabulary_Impl::Vocabulary;

pub mod Clean;

pub mod Input;

pub mod Input_With;

pub mod Inputs;

pub mod Inputs_Digest;

pub mod Missing;

pub mod Output;

pub mod Output_With;

pub mod Outputs;

pub mod Outputs_Current;

pub mod Pathish;

pub mod Symbolic;
