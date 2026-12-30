//! # DeriveEditor::Editor::Extract: one parsed module into the IR a consumer reads
//!
//! ## Contract
//!
//! - `Fn(Request) -> Result<Projection, Vec<String>>`: parses one module and
//!   projects the selected exported class, enum or `createDecorator` service
//!   binding into the owned `Projection`.
//! - `Import(Text, Path) -> Result<Vec<Import>, Vec<String>>`: returns the
//!   named imports of one module.
//! - `Has(Text, Path, Type) -> Result<bool, Vec<String>>`: reports whether one
//!   module declares an exported class with the given name.
//! - `MUST` lower statics before instances so an instance forward sees which
//!   statics were realised; a forward to an unrealised static refuses the
//!   member (mechanism: two passes and `Lower::Scope::Operation`).
//! - `MUST` give every class member either a body or an `Unsupported` reason
//!   (mechanism: one `Operation` per member in `Slot`).
//! - `MUST` flatten inherited fields base-first and emit inherited instance
//!   operations as `Delegate` forwarders (mechanism: `Extends`/`Known`).
//! - `MUST` record the `number` domain decision and interface-to-struct
//!   collapse in `Diagnostic::Note` (mechanism: `Note` pushes).
//! - Refuses a module without the selected class or enum with `Err` (mechanism:
//!   `Result` and `match`).
//! - Refuses a partial default, an unspellable parameter type, a static default
//!   reading `this`, and an undeclared multi-return union as `Unsupported` on
//!   that member (mechanism: `Attempt`).
//!
//! ## Limits
//!
//! - Does not project a class that is not exported: `export` declarations are
//!   read for classes, enums and services, together with a local class or enum
//!   that an out-of-line `export default Name` or `export { Name }` exports.
//! - Does not project inherited operations' bodies: an inherited instance
//!   operation is a forwarder with `Body:None` and `Delegate:Some(Base)`.
//! - Does not resolve a generic type annotation; a named annotation is returned
//!   as written, a one-level qualified name (`ns.Member`) projects as its
//!   member name, and an unknown annotation becomes `Unsupported`.
//! - Does not map a constructor body: constructor parameter properties become
//!   fields and construction belongs to the consumer.
//! - Leaves `SourceIdentity::Dependency` empty.
//!
//! Cohesive mechanism: `Request`, `Fn`, `Import` and `Has` share one selection
//! and type-resolution vocabulary; the private `Extractor`, `Pending`,
//! `PendingParameter`, `Found`, `Attempt`, `TypeName`, `TypeOf`, `Collapse`,
//! `Union_`, `Decorator`, `Site`, `Imports`, `Probe`, `SpanOf`, `Mutated`,
//! `Inferred`, `ContainsThis` and `Fingerprint` helpers serve only those
//! entries, and splitting them would duplicate the type rules.

#[path = "Extract/Contract.rs"]
pub mod Contract;

#[path = "Extract/Import.rs"]
pub mod Import;

#[path = "Extract/Projection.rs"]
pub mod Projection;

#[path = "Extract/Type.rs"]
pub mod Type;
