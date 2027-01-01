//! # DeriveChannel::Channel::Extract: a macro table read as data
//!
//! ## Contract
//!
//! - `Fn(Text, Path, Macro) -> Result<Vec<Event::ProjectEventRow>,
//!   Vec<String>>`: parses the Rust source and returns the `Variant => "wire"`
//!   pairs of the first top-level `Macro` invocation, in source order.
//! - `Aliases(Text, Path) -> Result<Vec<(String, String)>, Vec<String>>`:
//!   returns every `("Rust", "TypeScript")` pair of the `const Aliases`
//!   declaration in the source, whether that declaration is a module item or a
//!   local item inside a test function.
//! - `Relay(Text, Path, Events) -> Result<Vec<Relay::ProjectRelay>,
//!   Vec<String>>`: reads every top-level array-of-arrays pair whose first
//!   element is a string literal or a `SkyEvent.<Variant>` member resolved
//!   through `Events`, and whose second is a call with a string-literal first
//!   argument.
//! - `Closure(Events, Calls) -> Vec<Route::ProjectRoute::Struct>`: joins each
//!   call's variant to the wire name the table states; a call whose variant the
//!   table omits yields no route.
//! - `Call(Text, Path) -> Result<Vec<Call::ProjectCall>, Vec<String>>`: walks
//!   free functions and `impl` methods for `SkyEvent::Enum::<Variant>.AsStr()`
//!   calls.
//! - `MUST` keep the table in declaration order (mechanism: `Vec`).
//! - `RouteTable::Fn::Fn(Text, Path)`: reads the `Route::Alias`,
//!   `Route::Predicate`, `Route::Tier` and `Route::Swallow` constants of the
//!   same Rust module as typed rows.
//! - Refuses a source that does not parse, a table body that does not parse and
//!   a missing invocation with `Err(Vec<String>)` prefixed with `Path`
//!   (mechanism: `Result` and `syn`).
//!
//! ## Limits
//!
//! - Does not expand the macro; it parses the invocation tokens.
//! - Reads only the first top-level item whose macro path is `Macro`.
//! - `Aliases` reads only a `const Aliases` whose initializer is a literal
//!   array of string pairs; a computed alias table yields no rows.
//! - `Relay` reads only top-level variable declarations whose initialiser is an
//!   array; it does not verify that the call's argument is a DOM event, and it
//!   leaves out a pair whose channel is neither a string literal nor a known
//!   `SkyEvent` variant.
//! - `Call` descends only into `syn::Item::Fn` and `syn::Item::Impl` methods,
//!   not into closures or nested functions.
//!
//! Cohesive mechanism: `Fn`, `Relay`, `Closure` and `Call` are the stages of
//! one channel derivation; the private `Table`, `AliasPairs`, `RelayExtractor`,
//! `Collect`, `Channel`, `Walk`, `Visit` and `Variant` helpers serve only the
//! stage beside them.

#[path = "Extract/AliasPairs.rs"]
pub mod AliasPairs;

#[path = "Extract/Aliases.rs"]
pub mod Aliases;

#[path = "Extract/Call.rs"]
pub mod Call;

#[path = "Extract/Closure.rs"]
pub mod Closure;

#[path = "Extract/Fn.rs"]
pub mod Fn;

#[path = "Extract/Relay.rs"]
pub mod Relay;

#[path = "Extract/RouteTable.rs"]
pub mod RouteTable;

#[path = "Extract/Table.rs"]
pub mod Table;
