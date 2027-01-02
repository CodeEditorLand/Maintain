//! # Provenance::Digest::Session::Declared: memoized declared input/output classification
//!
//! ## Contract
//!
//! - `Input::Fn` / `Output::Fn` memoize one declared row; `Compute_Input::Fn` / `Compute_Output::Fn` classify and digest it over the session root and snapshot.
//!
//! ## Limits
//!
//! - Rows are memoized per the original declared string for outputs and cleaned path for inputs.

pub mod Compute_Input;

pub mod Compute_Output;

pub mod Input;

pub mod Output;
