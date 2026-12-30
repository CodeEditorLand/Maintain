//! # Query::Demand::Contract: the stored question, its answer and its refusal reason
//!
//! ## Contract
//!
//! - `Request::Struct`: one Element's stored construction questions.
//! - `Demand::Struct`: one named question.
//! - `Reply::Struct`: one answered question.
//! - `Result::Type<T>`: the refusal reason alias, not an error chain.
//!
//! ## Limits
//!
//! - Does not answer or validate a question; `Session::Struct` and the
//!   evaluation internals own that.
//!
//! Schema index: `Contract` declares its four leaves.

pub mod Demand;

pub mod Reply;

pub mod Request;

pub mod Result;
