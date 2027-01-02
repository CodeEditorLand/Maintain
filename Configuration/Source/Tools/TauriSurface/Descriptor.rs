//! # Tools::TauriSurface::Descriptor: the `TauriSecurity.json` descriptor, capability policy rows and the single descriptor reader
//!
//! ## Contract
//!
//! - Schema index: declares the children `CapabilityPolicy`, `Descriptor`,
//!   `PrimaryPolicy`, `Read`, `ReadJSON`, `RemotePolicy`; holds no definition
//!   of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: the `TauriSecurity.json` descriptor, capability policy rows and the
//! single descriptor reader.

pub mod CapabilityPolicy;

pub mod Descriptor;

pub mod PrimaryPolicy;

pub mod Read;

pub mod ReadJSON;

pub mod RemotePolicy;
