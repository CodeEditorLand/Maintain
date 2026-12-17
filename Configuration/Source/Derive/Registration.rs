//! # Derive::Registration: service registrations as architectural facts
//!
//! ## What this is
//!
//! The derivation family that reads where upstream registers a service: the
//! contract, the implementation, and the container's lifecycle choice.
//!
//! ## Why it exists
//!
//! R11 established that Microsoft already supplies the boundaries Land was
//! reconstructing. A registration is one of them, and it is addressable without
//! interpreting the implementation behind it - which is exactly the kind of
//! fact a materializer can intervene at and a qualification can check.
//!
//! ## What it refuses
//!
//! - A behavioural description: this family reads registrations, not behaviour.
//! - A runtime claim: a registration states intent; whether the container ever
//!   instantiates it is an execution fact.
//!
//! Schema index: `Registration` declares its child modules.

pub mod Extract;

pub mod Project;
