//! # CodegenProduct::Product::Environment: resolve the `.env.Land*` environment
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path) -> Type<BBTreeMap<String, String>>`: resolve the
//!   `.env.Land*` environment with the production answer from `Production::Fn`.
//! - `WithProduction::Fn(LandRoot:&Path, Release:bool) ->
//!   Type<BBTreeMap<String, String>>`: resolve the same set with an explicit
//!   production answer.
//! - `MUST` let a caller variable win only for `Tier*`, `Product*`, `Network*`
//!   and the keys in `Common::Environment::Keys::Caller` (mechanism:
//!   `CallerKey` passed to `Resolve_Map`).
//! - Refuses a malformed environment file or a value needing shell expansion
//!   (mechanism: `Resolve_Map` error mapped to `Enum::Refused`).
//!
//! ## Limits
//!
//! - Does not parse or order `.env.Land*` files itself;
//!   `Compositional::Environment::Resolve::Resolve_Map::Fn` owns the file order
//!   and strict parser.
//! - Does not evaluate shell expansion; a `$` or backtick outside single quotes
//!   is refused by `Resolve_Map`.
//! - Does not own the caller-key vocabulary; `Common::Environment::Keys` owns
//!   it.
//!
//! Implementation detail: the file order and strict parser live in
//! `Compositional::Environment::Resolve::Resolve_Map::Fn`; this module keeps
//! only the product caller-key policy (`Common::Environment::Keys::Caller`,
//! `CallerKey`) and adapts the result type.
//!
//! Cohesive mechanism: `Fn` delegates to `WithProduction`, and both share
//! `CallerKey`; splitting them would duplicate the caller-key policy.
//!
//! Schema index: `Environment` declares its children and owns no definition of
//! its own.

mod CallerKey;

pub mod Fn;

pub mod WithProduction;
