//! # Provenance::Digest::Session::Declared: memoized declared input/output classification
//!
//! ## Contract
//!
//! - `Input::Fn` / `Output::Fn` are thin views over
//!   `Hosted::Certificate::Session::Struct::{Declared_Input, Declared_Output}`
//!   with the Maintain ledger `Vocabulary`; the memo maps live in the Hosted
//!   session.
//!
//! ## Limits
//!
//! - Rows are memoized per the cleaned path for inputs and the declared string
//!   for outputs.

pub mod Input;

pub mod Output;
