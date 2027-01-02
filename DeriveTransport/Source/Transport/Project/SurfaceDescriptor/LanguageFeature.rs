//! # DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature: LanguageFeatures provider kind and ExtHost protocol rows
//!
//! ## Contract
//!
//! - `ProviderRows`: provider kind and ExtHost protocol descriptor rows from
//!   upstream facts and the typed ProviderType owner.
//! - `ProviderTypeVariants`: explicit-discriminant enum variants of the typed
//!   ProviderType source.
//! - `AssignMethods`: best word-match assignment of fact methods to variants.
//! - `SplitWords`, `VariantWords`, `MethodWords`, `WordMatches`, `WordsMatch`:
//!   word helpers behind the assignment.
//!
//! ## Limits
//!
//! - Internal to `SurfaceDescriptor`; reads upstream facts and the typed
//!   ProviderType owner only.

#[path = "LanguageFeature/AssignMethods.rs"]
pub mod AssignMethods;

#[path = "LanguageFeature/MethodWords.rs"]
pub mod MethodWords;

#[path = "LanguageFeature/ProviderRows.rs"]
pub mod ProviderRows;

#[path = "LanguageFeature/ProviderTypeVariants.rs"]
pub mod ProviderTypeVariants;

#[path = "LanguageFeature/SplitWords.rs"]
pub mod SplitWords;

#[path = "LanguageFeature/VariantWords.rs"]
pub mod VariantWords;

#[path = "LanguageFeature/WordMatches.rs"]
pub mod WordMatches;

#[path = "LanguageFeature/WordsMatch.rs"]
pub mod WordsMatch;
