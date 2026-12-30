//! # CodegenServices::Services: the Sky bridge service-bag declarations from the typed authored manifest
//!
//! ## Contract
//!
//! - `Manifest`: the authored typed row set owned by `Record::Manifest::Fn`:
//!   the header, the `__CEL_SERVICES__` declaration, and one `Row` per
//!   `Services.d.ts` interface, bag key or derived shape; it lives in typed
//!   Rust, not JSON.
//! - `Facts::Fn(LandRoot:&Path) -> Type<(Vec<Store::Contract::Service::Type>,
//!   Vec<Store::Contract::Schema::Type>)>`: read the `services` and `schemas`
//!   fact rows through `Build::Contract::Fact::Read::Fn` from the generated
//!   fact tree (or the legacy store when enabled).
//! - `Check::Validate::Fn(Manifest, Services, Schemas) -> Result<(), String>`:
//!   every interface/bag row names one unique row; every fact reference
//!   resolves by ID, module, line and `SourceSHA256`; every non-empty
//!   `FactMember` exists in its upstream schema; no interface or bag key
//!   repeats.
//! - `Render::Fn(Manifest) -> Type<String>`: emit the exact `Services.d.ts`
//!   text through the TypeScript machine from the manifest's `Header`, `Doc`,
//!   `Members`, `BagKeys` and parsed `Declare` without the tsrs gate; `Run::Fn`
//!   hands the text to `Generator::CodegenEngine::Engine::Emit::Write`, whose shared write stage
//!   gates each changed `.ts` output once at its real path, stamps provenance,
//!   inlines and compares before writing.
//! - `Run::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: load the typed
//!   manifest and facts, validate the manifest against the fact rows, render,
//!   write `Element/Sky/Source/Function/Sky/Bridge/Services.d.ts`, the compact
//!   `Services.Registry.ts` keys/reader module, the lazy `Services.Table.ts`
//!   row table and the Common Rust service registry through
//!   `Generator::CodegenEngine::Engine::Emit::Write` only when their bytes differ and `DryRun`
//!   is false, and return whether any changed.
//! - `MUST` read the committed declarations through the shared
//!   `Syntactic::TypeScript::Parse` boundary and `Machine::Read`, never a local
//!   `oxc_parser::Parser::new` (mechanism: `Inspect::Interfaces`,
//!   `Inspect::BagKeys`).
//! - `MUST` refuse a manifest row whose fact does not resolve to the committed
//!   fact tree (mechanism: `Check::Validate::Fn` over
//!   `Build::Contract::Fact::Read::Fn` rows).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and compares without writing).
//! - Refuses an unresolved fact, an absent fact member or a write failure as
//!   `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not extract new fact rows from upstream; the typed manifest names the
//!   rows Rest already generated.
//! - Does not verify the rendered declarations type-check against the upstream
//!   interfaces; `FactMember` records the member name and
//!   `Gate::Check::Surface::Services_Parity::Fn` checks it exists in the schema
//!   row.
//! - Does not check the result of `create_dir_all`; the generated directory
//!   already exists in the tree.
//!
//! Because: the service bag is a projection of the authored manifest plus the
//! Rest fact tree, so the generator, the parity gate and `Codegen --Check`
//! compare the same rows.
//!
//! Schema index: `Services` declares its children and owns no definition of
//! its own.

pub mod Constants;

pub mod Check;

pub mod Facts;

pub mod Inspect;

pub mod Record;

pub mod Registry;

pub mod Render;

pub mod Run;
