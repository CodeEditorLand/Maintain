//! # Contract::Render: deterministic TypeScript codecs and Rust DTOs
//!
//! ## Contract
//!
//! - `TypeScript_Runtime(&Output)`: renders
//!   `Element/Common/TypeScript/Generated/Contract/CrossLanguage/CodecRuntime.
//!   ts` - the shared compact positional codec runtime (`Define_Codec`,
//!   `Define_Tuple_Codec`, `Define_Container_Codec`,
//!   `Define_Tuple_Container_Codec`, primitive tags, field modes, thunked
//!   references and array type descriptors) imported by the shared and family
//!   modules; the container codec factories map flat wire JSON <-> canonical
//!   `Container<Kind>` rows (NoticeID + Body). It is not re-exported by the
//!   compatibility barrel, so the barrel's export surface stays unchanged.
//! - `TypeScript_Shared(&Output)`: renders
//!   `Element/Common/TypeScript/Generated/Contract/CrossLanguage/Shared.ts` -
//!   the shared `Codec`/`JSONValue` runtime surface plus the DTO types
//!   referenced by another contract family (closed over the shared types' own
//!   references), importing `JSONValue` from the shared Common Boundary owner
//!   (`Element/Common/TypeScript/Function/Boundary.ts`) instead of inlining it;
//!   shared DTO structs/tuples are canonical `Container<Kind>` rows
//!   (`<Name>Body` + `<Name>Kind extends Kind` + `<Name> =
//!   Container<<Name>Kind>`
//!   + `Create<Name>`); shared DTO codecs use the compact positional runtime
//!   and map flat wire JSON <-> Container rows.
//! - `TypeScript_Family(&Output, <Family>)`: renders one contract family as
//!   `Element/Common/TypeScript/Generated/Contract/CrossLanguage/<Family>.ts` -
//!   only that family's generated Container row kinds (`<Name>Body`,
//!   `<Name>Kind`, `<Name>` alias, `Create<Name>`) plus compact positional
//!   `Define_Container_Codec`/`Define_Tuple_Container_Codec` rows whose
//!   `encode`/`decode` bodies live in `CodecRuntime`, importing `Codec`,
//!   `JSONValue` and any shared DTO types from `./Shared.js` and the canonical
//!   Container owner types from `@codeeditorland/common/Target/Function/
//!   Container.js`.
//! - `TypeScript(&Output)`: renders the compatibility barrel
//!   `Element/Common/TypeScript/Generated/Contract/CrossLanguage.ts`
//!   re-exporting `Shared` and every family module in schema contract order, so
//!   existing exports/values/order are unchanged while consumers that need one
//!   family evaluate only that module.
//! - `Rust(&Output)`: renders
//!   `Element/Common/Configuration/Source/Generated/Contract/CrossLanguage.rs`
//!   - serde structs/tuple structs with camelCase wire names, snake_case Rust
//!   fields, `alias`, `skip_serializing_if` and the file-level `use` block at
//!   the end; no literal test module is emitted (schema/round-trip behavior is
//!   owned by the generator freshness gate and canonical DTO contract tests).
//! - Both banners carry the generator identity and the canonical schema digest;
//!   output is deterministic (schema order, no timestamps, trailing newline).
//! - `Invariants`: the computed schema/type/check invariants attached to the
//!   one `Maintain.Codegen.DTO` certificate. There is no separate contract
//!   domain, certificate or `Contract` CLI verb: the DTO domain owns both
//!   artifact rows and its `DTO/Certificate.json` is the one checked-in
//!   certificate.
//!
//! ## Limits
//!
//! - Rendering only; writes happen through the DTO domain's
//!   `Hosted::Derivation::Machine::Emit`.
//! - The generated Rust test module is authored by this renderer but runs only
//!   when the artifact is compiled into a test target.
//!
//! ## Hierarchy
//!
//! - Const leaves one per former `pub const` / private runtime body.
//! - Function leaves one per former function: public TypeScript_Path_Of, Module, Shared_Names, Contract_Names, Generator, TypeScript_Shared, TypeScript_Family, TypeScript, TypeScript_Runtime, Rust, Invariants; all other helpers `pub(super) fn Fn`.
//! - 49 leaf modules in original declaration order; no `pub use`.

pub mod TypeScript_Path;

pub mod TypeScript_Directory;

pub mod TypeScript_Shared_Path;

pub mod TypeScript_Runtime_Path;

pub mod TypeScript_Path_Of;

pub mod Rust_Path;

pub mod Module_Path;

pub mod Module;

pub mod Line;

pub mod Ts_Type;

pub mod Field_Mode;

pub mod Ts_Type_Spec;

pub mod Is_JSON;

pub mod Runtime_Import;

pub mod Boundary_Type_Import;

pub mod Shared_Import;

pub mod Type_Expr_References;

pub mod Type_References;

pub mod Shared_Names;

pub mod Contract_Names;

pub mod Generator;

pub mod Render_Ts_Type;

pub mod Render_Ts_Chunk;

pub mod Render_Ts_Chunks;

pub mod Trim_Trailing_Blank;

pub mod Ts_Title;

pub mod Ts_Module;

pub mod Generated_Note;

pub mod Ts_Header;

pub mod Ts_Preamble;

pub mod TypeScript_Shared;

pub mod TypeScript_Family;

pub mod TypeScript;

pub mod TypeScript_Runtime_Body;

pub mod TypeScript_Runtime;

pub mod Render_Ts_Row_Kind;

pub mod Render_Ts_Struct;

pub mod Render_Ts_Tuple;

pub mod Rust_Type;

pub mod Snake;

pub mod Upper_Snake;

pub mod Serde_Camel;

pub mod Rust_Field_Identifier;

pub mod Render_Rust_Struct;

pub mod Render_Rust_Tuple;

pub mod Rust;

pub mod Render_Rust_Chunk;

pub mod Count;

pub mod Invariants;

