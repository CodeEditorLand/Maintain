//! # DeriveTransport::Transport::Project: the derived transport manifest rows
//!
//! ## Contract
//!
//! - `DispatchGraph`: the compact typed dispatch projection (`Key`,
//!   `Channel`, `Method`, `Origins`, `Owner`, `Request`, `Response`, `Handler`,
//!   `Swallow`, `Timeout`): one row per `SkyEvent/` manifest entry plus one
//!   `Swallow/<pattern>` policy row per Common `Route::Swallow` declaration,
//!   projected from the same model and refusing any entry whose route family is
//!   unclassified. Non-SkyEvent manifest entries stay owned by the manifest and
//!   are not repeated.
//! - `Model`: the derived manifest (`Entries`, `Channels`) and the classified
//!   source rows (`Classified`) that are not manifest rows; every row reuses
//!   the `Common::Transport::Manifest::Entry` types, never a parallel row type.
//! - `Classified`: one source row that is not a manifest row, carrying its
//!   source table (`EffectClaim`, `Protocol`, `CommonRoute`, `ChannelServer`,
//!   `RestChannel`, `Proxy`, `Surface`, `Command`, `MainThreadProtocol`,
//!   `ChannelStub`), its source id and why it is not a manifest row.
//! - `ClaimNames(Entries, Channels) -> BBTreeSet<String>`: the transport-name
//!   index an effect claim resolves against: handler wires, shape names,
//!   channel ids, channel methods, channel events and handler functions,
//!   normalised (leading `$` dropped, lowercased) with the last `:`/`.` segment
//!   and the `$` tail also indexed.
//! - `ClaimMatches(Method, Names) -> bool`: whether one claim method resolves
//!   against the index; `ClaimFor(Entry, Claims)` picks the first sorted claim
//!   that matches the entry's handler wire or shape name.
//! - `MUST` keep every derived row owned: the model holds no borrow from a
//!   parsed source or the fact tree (mechanism: owned `String`/`Vec` rows).
//!
//! ## Limits
//!
//! - A claim is a routing pattern, not a transport row: a `Prefix`, `Suffix` or
//!   `Gate` claim cannot name one wire and is classified by kind.
//! - `ClaimMatches` folds case, a leading `$` and the last segment only; it
//!   does not evaluate a claim's own predicate.

#[path = "Project/Claim.rs"]
pub mod Claim;

#[path = "Project/Classified.rs"]
pub mod Classified;

#[path = "Project/DispatchGraph.rs"]
pub mod DispatchGraph;

#[path = "Project/Model.rs"]
pub mod Model;

#[path = "Project/Name.rs"]
pub mod Name;

#[path = "Project/SurfaceDescriptor.rs"]
pub mod SurfaceDescriptor;

#[path = "Project/TypeShape.rs"]
pub mod TypeShape;
