//! # Tools::TauriSurface::Manifest::Certificate: the certificate generator, engine and renderer
//!
//! ## Contract
//!
//! - Schema index: declares the children `Engine`, `Generator`, `Render`; holds
//!   no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: the certificate generator, engine and renderer.

pub mod Engine;

pub mod Generator;

pub mod Render;
