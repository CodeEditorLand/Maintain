//! # FeatureCore::Registry::Reactor: ReactorBackend membership and forward tables
//!
//! ## Contract
//!
//! - `Umbrella_Members::Const`: the canonical `ReactorBackend` members.
//! - `Not_Umbrella::Const`: declared slices intentionally outside the umbrella.
//! - `Umbrella_Forward::Const`: build-dependency features the umbrella forwards.
//!
//! ## Limits
//!
//! - Pure classification data; `Profile_Descriptor::Invariants` checks the authored manifest.
//!
//! Schema index: this file declares its children and holds no definition of its own.

pub mod Not_Umbrella;

pub mod Umbrella_Forward;

pub mod Umbrella_Members;
