//! # Codegen::Sync::Registry::Route: the channel route mirror from Derive::Channel
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path) -> Type<Artefact::Struct>`: read the
//!   `Route::Alias`, `Route::Predicate`, `Route::Tier` and `Route::Swallow`
//!   constants through `Derive::Channel::Extract::RouteTable::Fn::Fn`, render
//!   `ChannelRouteMap.ts` and return its path and text.
//! - `MUST` sort the alias rows by channel, the predicate rows by prefix, the
//!   tier rows by prefix and the swallow rows by channel, so the mirror is
//!   independent of declaration order (mechanism: `sort_by`).
//! - `MUST` render through the sibling `ChannelRouteMap.ts` skeleton and the
//!   `Syntactic::TypeScript::Machine`: the alias and tier declarations are
//!   `Model::Value::Enum::Object_Spaced`, the predicate list and swallow rows
//!   are `Model::Value::Enum::Array_Inline` of `InlineArray`, and all four are
//!   patched at their OXC spans (mechanism: one `Machine::Entry::Render::Fn`
//!   call).
//! - `MUST` derive the rows from the syntax-aware extractor, never from a regex
//!   over the file text (mechanism: the one extract call).
//! - `MUST` refuse empty alias, predicate, tier or swallow sets naming the
//!   source path (mechanism: empty check mapped to `Enum::Manifest`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Does not resolve a channel prefix to a wire; Wind's `ChannelRoute.ts` owns
//!   that.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.
//!
//! Because: the route metadata is data in one Rust module, so the build can
//! render the mirror without a human running a generator.
//!
//! Schema index: `Route` declares its children and owns no definition of its
//! own.

pub(crate) mod Constants;

pub mod Fn;

mod Render;
