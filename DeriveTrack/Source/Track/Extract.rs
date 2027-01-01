//! # DeriveTrack::Track::Extract: the dispatcher and its domains, read structurally
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Result<Vec<Domain::ProjectDomain>, Vec<String>>`: read
//!   the dispatcher at `Root` with `.rs` appended for the ordered
//!   `Try!`/`TryDeclining!` sequence, descending into the generated
//!   `EffectClaims::Domain` branch so a conditionally reached domain keeps its
//!   place, then each `<Root>/<Name>/Matches.rs` for the predicate its
//!   `Matches::Fn` states and `<Root>/<Name>/CreateEffect.rs` for the
//!   operations its `CreateEffect::Fn` implements, returning one
//!   `Domain::ProjectDomain` per domain in dispatcher order.
//! - `Compare(Domains:&[Domain::ProjectDomain]) ->
//!   Vec<Selection::ProjectSelection>`: for each domain, compare the exact
//!   methods its predicate claims with the operations its handler implements
//!   and report `Unimplemented` and `Unclaimed`.
//! - `MUST` assign `Order` from the domain's position in the dispatcher
//!   sequence (mechanism: enumeration index in `Fn`).
//! - `MUST` read only the outer `match` on `MethodName` (mechanism: `Find`).
//! - Refuses a missing dispatcher `Fn`, a missing `Try!` sequence, a missing
//!   `Matches::Fn` or `CreateEffect::Fn`, an unreadable or unparseable file,
//!   and a pool error (mechanism: `Result<_, Vec<String>>`).
//!
//! ## Limits
//!
//! - Reads top-level function declarations only; a nested match inside a
//!   handler cannot become an external operation.
//! - A `Matches` body with no `match` is classified from its last expression
//!   only; an unclassified form becomes `Other`, never a prefix.
//! - Does not repair a discrepancy; `Compare` reports it.
//! - `Root` is the dispatcher path without its `.rs` extension; the child
//!   modules are read beneath it as `<Root>/<Name>/Matches.rs` and
//!   `<Root>/<Name>/CreateEffect.rs`.
//!
//! Because: the dispatcher's behaviour is the interaction of three lists, and
//! parsing them gives the implemented set, the claimed set and the precedence
//! exactly.
//!
//! Implementation detail: `Module`, `Accepts`, `Read`, `Order`, `Collect`,
//! `Collect_Else`, `Function`, `Find`, `Forms`, `ExprForms`, `Arms`,
//! `Patterns`, `IsMethod`, `Literal` and `Text` are used by `Fn` and `Compare`
//! alone.

#[path = "Extract/Compare.rs"]
pub mod Compare;

#[path = "Extract/Dispatcher.rs"]
pub mod Dispatcher;

#[path = "Extract/Fn.rs"]
pub mod Fn;

#[path = "Extract/Form.rs"]
pub mod Form;

#[path = "Extract/Module.rs"]
pub mod Module;
