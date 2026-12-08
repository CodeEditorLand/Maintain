//! # Derive::Track: one dispatcher into its selection algebra
//!
//! ## What this is
//!
//! The extraction context for Track: the ordered domain list, each domain's
//! predicate, and each domain's implemented operations, read from the Rust
//! source that runs today.
//!
//! ## Why it exists
//!
//! Track keeps three representations of the same fact - which methods a domain
//! claims, which it implements, and which domain is tried first - and they have
//! drifted. A structural reading makes the drift visible as data instead of as
//! a runtime error nobody attributes to the dispatcher.
//!
//! ## What it refuses
//!
//! - A textual scan: only the outer `match` on the method name is read, so a
//!   nested handler-internal match cannot become an external operation.
//! - An approximate predicate: a form this vocabulary does not name is recorded
//!   as `Other`, never widened into a prefix.
//! - A behavioural change: the extraction reports what the source does, not
//!   what it should do.
//!
//! Schema index: `Track` declares the extraction and its records.

pub mod Extract;

pub mod Project;
