//! # CodegenSync::Sync::Registry::Channel: the channel mirror from DeriveChannel::Channel
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path) -> Type<Output::ChannelOutputRow>`: render the
//!   `DefineChannels!` table through `CodegenSync::Sync::Mirror` into the main
//!   `Channel.ts` barrel, the compact `Channel.Constants.ts` startup projection
//!   (`ChannelRoutePrefixes` plus the declared `Startup` variants) and the lazy
//!   `Channel.Table.ts` full row table
//!   (`Generator::Codegen::Engine::Table::Render`: the rows are a
//!   `Model::Value::Enum::Object_Spaced` patched into the `default` table at
//!   its OXC span) with the channel destination, aliases and `satisfies` type.
//! - `MUST` read the alias pairs from the Common source's `const Aliases`
//!   from `Common::IPC::Descriptor::Table::Aliases()` (the Descriptor
//!   `Row::Ts_Alias` metadata rows), never from a local table or alias file.
//! - `MUST` derive the rows from `DeriveChannel::Channel::Extract::Fn::Fn` with
//!   the `DefineChannels` macro, never from a regex over the file text
//!   (mechanism: the one `Mirror::Pairs::Fn` call).
//! - `MUST` refuse an empty table naming the source path (mechanism: the
//!   `Mirror::Rows::Fn` check).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Output::ChannelOutputRow` holding the three
//!   `Artefact`s).
//!
//! ## Limits
//!
//! - The Common source-text mirror tests were pruned: this generator plus the
//!   generated-output freshness gate enforce the mirror from the one table.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.
//!
//! Because: the mirror is a projection of one derived table, so a build can
//! render it without a human running a generator.
//!
//! Schema index: `Channel` declares its children and owns no definition of its
//! own.

pub mod Constants;

pub mod Fn;

pub mod Output;

pub mod Render;
