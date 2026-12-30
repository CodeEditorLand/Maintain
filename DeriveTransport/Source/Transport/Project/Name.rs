//! # DeriveTransport::Transport::Project::Name: the normalised spelling and segment helpers of the transport-name index.
//!
//! ## Contract
//!
//! - `Normalise`: the normalised spelling of one transport name: a leading `$`
//!   dropped and the value lowercased.
//! - `LastSegment`: the last `:` or `.` segment of a normalised name.
//! - `Add`: index one value under its full, last-segment and `$`-tail
//!   spellings.
//!
//! ## Limits
//!
//! - Folds case and the last segment only; it does not evaluate a pattern.
//!
//! Because: the claim resolver and the index builder share one spelling rule.

#[path = "Name/Add.rs"]
pub mod Add;

#[path = "Name/LastSegment.rs"]
pub mod LastSegment;

#[path = "Name/Normalise.rs"]
pub mod Normalise;
