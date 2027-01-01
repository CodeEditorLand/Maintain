//! # ServiceGraph: static service graph over the workbench DI, the Sky/Wind `__CEL_SERVICES__` bag and Mountain's Tauri managed state
//!
//! ## Contract
//!
//! - Read-only static analysis over the Land root: authored
//!   TypeScript/JavaScript is parsed through
//!   `Syntactic::TypeScript::Parse::File` (OXC), authored Rust through
//!   `syn::parse_file`; the generated Rest service facts (`services.json`,
//!   `consumers.json`) supply the service declarations and consumer edges. No
//!   file is written by the analysis.
//! - `Validate::Fn(Root, Options) -> Result<Result::ServiceGraphResultRow,
//!   String>` runs every check and returns named findings (errors fail the
//!   gate, warnings are advisory), the summary counts and the reusable graph,
//!   analysis, bag and Tauri structures.
//! - `BuildWorkbenchGraph::Fn`, `AnalyzeWorkbenchGraph::Fn`,
//!   `BuildBagGraph::Fn`, `BuildTauriStateGraph::Fn`, `DisabledImpact::Fn`,
//!   `ProfileReachability::Fn` are independent reusable entry points over the
//!   same structures.
//! - `Report::JSON::Fn` projects a validation result into the machine-readable
//!   report shape; the CLI prints text or JSON and exits non-zero on errors.
//!
//! ## Graph
//!
//! - Workbench DI: `registerSingleton(IX, Impl, mode)` and `new SyncDescriptor`
//!   sites in `Dependency/Microsoft/Dependency/Editor/src/vs/**` are resolved
//!   to the service facts through the file's imports and cross-module
//!   `refineServiceDecorator` aliases. `serviceCollection.set(IX, ...)` /
//!   `registerInstance(IX, ...)` sites are recorded as instance registrations
//!   when the identifier resolves. `consumers.json` contributes the consumer
//!   edges (`Service -> Module`).
//! - Service bag: `Element/Sky/Source/Function/Sky/Bridge/Services.d.ts`
//!   declares the `CelServicesProbe` keys; the object literal assigned to
//!   `globalThis.__CEL_SERVICES__` in `CELExposeAccessor.ts` populates them;
//!   `Element/Sky/Source` and `Element/Wind/Source` read them.
//! - Tauri state: `State<'_, T>` / `State<T>` parameters and `app.state::<T>()`
//!   calls in Mountain's Rust sources consume managed state; `.manage(expr)`
//!   calls provide it. The managed type of each provider is derived from the
//!   Rust source itself (`Arc::new(T::...)`, `T::Struct(...)`, `let` bindings
//!   in the same file, struct field types such as `Prepared.AppStateArc`, and
//!   `use ... as Alias` / `pub type Type = ...` definitions), not from an
//!   authored table.
//!
//! No allowlists: known drift is reported as a warning derived from the same
//! sources, never suppressed by a hand-maintained key list.
//!
//! ## Limits
//!
//! - OXC/syn AST extraction, not a TypeScript or Rust type checker: re-exported
//!   or computed decorators, spread objects and macro-generated registrations
//!   are invisible. A `registerSingleton(id, ...)` call whose first argument is
//!   neither a known decorator name nor locally declared is treated as a
//!   dynamic helper (`dynamic`); service collections held in non-standard
//!   variable names are not resolved (`dynamic-only`).
//! - Bag reader detection is AST-based: a key mentioned only in a comment or a
//!   string is not a read (the retired Node regex counted such mentions).
//!   `.astro` files are not parsed as TypeScript/JavaScript.
//! - Only `CelServicesProbe` top-level property keys are read from the
//!   declaration; keys added to the accessor outside the literal (for example
//!   `Object.assign` after the object) are invisible.
//! - Rust provider inference covers the shapes Mountain uses today; a provider
//!   expression it cannot classify is listed as `unresolved` and is not counted
//!   as managed, so a consumer of that type fails the gate until the shape is
//!   supported.
//! - `ProfileReachability` joins the static graph with a caller-supplied
//!   reachable-side and disabled-module selection; joining it with the build
//!   profile/feature matrix is left to the caller.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

pub mod Constants;

pub mod Model;

pub mod Options;

pub mod Graph;

pub mod Analysis;

pub mod Bag;

pub mod Tauri;

pub mod Result;

pub mod Summary;

pub mod Profile;

pub mod ProfileResult;

pub mod DisabledImpactEntry;

pub mod DisableWitnessModules;

pub mod Facts;

pub mod WalkFiles;

pub mod NormalizePath;

pub mod NormalizeModule;

pub mod ParseFile;

pub mod ParseImports;

pub mod ParseRefinedDecorators;

pub mod ParseRegisterSingletonCalls;

pub mod ParseCollectionSets;

pub mod Resolver;

pub mod CreateDecoratorResolver;

pub mod BuildWorkbenchGraph;

pub mod AnalyzeWorkbenchGraph;

pub mod ParseBagDeclaration;

pub mod ParseAccessorBagKeys;

pub mod ParseAccessorResolves;

pub mod ReadBagReaders;

pub mod BuildBagGraph;

pub mod RustSource;

pub mod ParseStateConsumers;

pub mod ParseManageCalls;

pub mod ParseRustAliases;

pub mod ParseRustTypeNames;

pub mod BuildTauriStateGraph;

pub mod DisabledImpact;

pub mod ProfileReachability;

pub mod Validate;

pub mod Derive;

pub mod Report;

pub mod Check;
