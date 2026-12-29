//! # Codegen::Generator: the generators that emit product and protocol outputs
//!
//! ## Contract
//!
//! - `Schema index`: declares the generator children `DTO`, `Identity`,
//!   `DirectoryFence`, `Reverse` and `Services`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: these generators project authored or derived facts into consumer
//! trees, and each one owns its own write decision.
//!
//! Schema index: `Generator` declares the product and protocol generators.

pub mod DTO;

pub mod DiagnosticRegistry;

pub mod Endpoint;

pub mod EnvironmentDescriptor;

pub mod EnvironmentRegistry;

pub mod DirectoryFence;

pub mod Identity;

pub mod LanguageFeatureSurface;

pub mod MainThreadProtocol;

pub mod MainThreadProtocolInference;

pub mod ObjectOwnership;

pub mod PathLayout;

pub mod Protocol;

pub mod Reverse;

pub mod Services;

pub mod SkyBridgeAdapters;

pub mod Surface;

pub mod TerminalRegistry;

pub mod URISchemeRegistry;

pub mod ValueConverters;
