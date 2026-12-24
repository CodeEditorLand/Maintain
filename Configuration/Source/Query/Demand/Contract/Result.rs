//! # Query::Demand::Contract::Result: the refusal reason alias

/// A refusal reason, not an error chain.
pub type Type<T> = std::result::Result<T, String>;
