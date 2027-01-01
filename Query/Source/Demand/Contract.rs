//! # Query::Demand::Contract: the stored question, its answer and its refusal reason
//!
//! ## Contract
//!
//! - `Request::ContractRequestRow`: one Element's stored construction
//!   questions.
//! - `Demand::ContractDemand`: one named question.
//! - `Reply::ContractReply`: one answered question.
//! - `Result::ContractResultType<T>`: the refusal reason alias, not an error
//!   chain.
//!
//! ## Limits
//!
//! - Does not answer or validate a question; `Session::DemandSession` and the
//!   evaluation internals own that.
//!
//! Schema index: `Contract` declares its four leaves.

pub mod Demand;

pub mod Reply;

pub mod Request;

pub mod Result;
