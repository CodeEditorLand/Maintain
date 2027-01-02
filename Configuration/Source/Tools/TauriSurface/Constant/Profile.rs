//! # Tools::TauriSurface::Constant::Profile: profile capability and permission identifier prefixes and the opt-in ACL flag
//!
//! ## Contract
//!
//! - Schema index: declares the children `AclEnvironment`, `CapabilityPrefix`,
//!   `PermissionPrefix`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: profile capability and permission identifier prefixes and the
//! opt-in ACL flag.

pub mod AclEnvironment;

pub mod CapabilityPrefix;

pub mod PermissionPrefix;
