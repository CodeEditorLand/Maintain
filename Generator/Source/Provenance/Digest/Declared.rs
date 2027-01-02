//! # Provenance::Digest::Declared: declared input/output classification, cleaning and digest rows
//!
//! ## Contract
//!
//! - `Clean::Fn` is the one canonical declared-input path cleaner.
//! - `Input::Fn`, `Inputs::Fn`, `Input_With::Fn`, `Output::Fn` and `Output_With::Fn` classify and digest declared rows; `Symbolic::Fn`, `Missing::Fn` and `Pathish::Fn` are the shared row shapes/helper.
//! - `Inputs_Digest::Fn`, `Outputs::Fn` and `Outputs_Current::Fn` are the stage-cache declared input/output identities.
//!
//! ## Limits
//!
//! - In-memory projection only; derived snapshots are opened per call unless passed in.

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
