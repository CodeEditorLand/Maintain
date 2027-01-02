//! # Registry::Codegen::Run: codegen verb dispatch into the generator crates
//!
//! ## Contract
//!
//! - One leaf per `Codegen::Engine::Verb::Enum` variant: `Fn(Root, DryRun)`
//!   calls the generator crate entry point and returns whether output changed.
//!
//! ## Limits
//!
//! - Dispatch only; each generator owns its work.

pub(crate) mod Product;

pub(crate) mod Identity;

pub(crate) mod Endpoint;

pub(crate) mod Sync;

pub(crate) mod Contract;

pub(crate) mod Reconcile;

pub(crate) mod Tier;

pub(crate) mod DirectoryFence;

pub(crate) mod Reverse;

pub(crate) mod MainThreadProtocol;

pub(crate) mod Protocol;

pub(crate) mod LanguageFeatureSurface;

pub(crate) mod SkyBridgeAdapters;

pub(crate) mod Services;

pub(crate) mod Transport;

pub(crate) mod DTO;

pub(crate) mod Profiles;

pub(crate) mod DiagnosticRegistry;

pub(crate) mod EnvironmentRegistry;

pub(crate) mod URISchemeRegistry;

pub(crate) mod TerminalRegistry;

pub(crate) mod ValueConverters;

pub(crate) mod ObjectOwnership;

pub(crate) mod PathLayout;

pub(crate) mod EnvironmentDescriptor;

pub(crate) mod Route;

pub(crate) mod WindBridge;

pub(crate) mod Framework;

pub(crate) mod Alembic;


