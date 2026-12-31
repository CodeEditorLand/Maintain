//! # Query::Demand::Contract::Result: the refusal reason alias

/// A refusal reason, not an error chain.
pub type ContractResultType<T> = std::result::Result<T, String>;
