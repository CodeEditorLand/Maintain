//! # DeriveTransport::Transport::Project::Claim: the effect-claim resolution against the transport-name index.
//!
//! ## Contract
//!
//! - `ClaimNames(Entries, Channels) -> BBTreeSet<String>`: the transport-name
//!   index an effect claim resolves against.
//! - `ClaimMatches(Method, Names) -> bool`: whether one claim method resolves
//!   against the index.
//! - `ClaimFor(Entry, Claims)` picks the first sorted claim that matches the
//!   entry's handler wire or shape name.
//! - `Matches(Claim, Value)`: whether one claim method names one transport
//!   value.
//!
//! ## Limits
//!
//! - A claim is a routing pattern, not a transport row;
//!   `DeriveTransport::Transport::Fn::Fn` classifies a pattern claim by kind.
//!
//! Because: the effect claim table and the manifest resolve names through one
//! normalised index instead of comparing raw spellings.

#[path = "Claim/ClaimFor.rs"]
pub mod ClaimFor;

#[path = "Claim/ClaimMatches.rs"]
pub mod ClaimMatches;

#[path = "Claim/ClaimNames.rs"]
pub mod ClaimNames;

#[path = "Claim/Matches.rs"]
pub mod Matches;
