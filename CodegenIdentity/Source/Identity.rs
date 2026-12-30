//! # CodegenIdentity::Identity: the typed identity a product document yields
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read `product.json`,
//!   render the one TypeScript identity module through the TypeScript machine
//!   over the authored `ProductIdentity.ts` head into Common's generated
//!   package tree plus the compact scalar constants module
//!   `ProductIdentity/Constants.ts` re-exported by the main module, copy the
//!   document to the five `Destination` paths, and return whether any output
//!   changed.
//! - `MUST` read the one `product.json` through `Product::Read` (mechanism:
//!   single reader call).
//! - `MUST` write only when the bytes on disk differ from the produced bytes
//!   (mechanism: `Generator::CodegenEngine::Engine::Emit::Write` /
//!   `Generator::CodegenEngine::Engine::Emit::Apply` byte comparison).
//! - Refuses a missing or non-string required field among the eight
//!   (`applicationName`, `commit`, `dataFolderName`, `nameLong`, `nameShort`,
//!   `serverApplicationName`, `urlProtocol`, `version`) (mechanism:
//!   `Enum::Manifest` from `Decode::Required`).
//! - `MUST NOT` write in `DryRun`: both `Generator::CodegenEngine::Engine::Emit::Write` and
//!   `Generator::CodegenEngine::Engine::Emit::Apply` receive the flag and compare without
//!   writing (mechanism: the flag is forwarded to the generation effect
//!   interpreter).
//!
//! ## Limits
//!
//! - Does not validate optional fields: a non-string optional value is treated
//!   as absent by `Decode::Optional`.
//! - Does not verify the generated TypeScript compiles.
//! - Does not create a missing destination directory beyond what the
//!   `Eliminate` write stage does.
//!
//! Schema index: `Identity` declares its children and owns no definition of
//! its own.

mod Constants;

mod Decode;

pub mod BuildInfo;

pub mod Fn;

mod Render;

pub mod Typed;

mod Vocabulary;
