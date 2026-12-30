//! # DeriveReverse::Reverse::Protocol: the ext-host protocol index for reverse targets
//!
//! ## Contract
//!
//! - `Fn(Proxies:&[Store::Contract::Proxy::Type],
//!   Schemas:&[Store::Contract::Schema::Type]) -> Result<Struct, Vec<String>>`:
//!   read the Rest `Store::Contract::Proxy` and `Store::Contract::Schema` rows
//!   from `Target/Knowledge.redb` into an index of the `ExtHost*` proxy shapes,
//!   their `ExtHost*Shape` interface methods and signatures, the method owners
//!   (method name to the proxy IDs that declare it), the known shape names
//!   (proxy ID and interface name with `Shape` removed) and the
//!   `MainThread*Shape` method names.
//! - `MUST` refuse a proxy row whose named interface is absent from the
//!   `Store::Contract::Schema` rows as `Err(Vec<String>)` (mechanism: interface
//!   lookup).
//! - `MUST` collect both `ExtHost*Shape` and `MainThread*Shape` methods:
//!   `ExtHost*` proxies are the reverse targets and `MainThread*` shapes are
//!   recorded separately so a reverse target is never confused with a
//!   main-thread callback (mechanism: `Members` vs `MainThread`).
//!
//! ## Limits
//!
//! - Reads declarations only; it does not resolve call sites, overloads or
//!   inherited members. A method declared only on an extended interface is
//!   absent, which is why the authored `RouteBindings` and `RouteKindOverrides`
//!   tables exist.
//! - Does not parse TypeScript; the Rest fact rows already carry the interface
//!   member names and signature text.
//!
//! Because: the reverse targets must come from the protocol declarations rather
//! than from the hand tables the generator replaces.

#[path = "Protocol/Fn.rs"]
pub mod Fn;

#[path = "Protocol/Struct.rs"]
pub mod Struct;
