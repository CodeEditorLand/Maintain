```rust
//! # Generated::RPC: Mountain RPC handler rows
//!
//! ## Contract
//!
//! - `Handler`: one generated row for an `ExtHostRPC/<Shape>` surface, with
//!   `Surface`, `Shape`, `Side`, `Tile`, `Match`, `Provider` and `State`.
//! - `HANDLERS`: the rows sorted by `Surface`; `DIGEST` is the SHA-256 over
//!   each row's `|`-joined cells; `COUNT` is the row count. All four tables
//!   share one private `STRINGS` pool and packed `u16` columns decoded by
//!   const builders, preserving the public row structs, constants, digests and
//!   sorted slices without repeating per-row string literals.
//! - `Find(<Surface>) -> Option<&'static Handler>` and `Known(<Surface>) ->
//!   bool` binary-search the sorted handler rows by exact surface name.
//! - `Method`: one generated row for an exact `ExtHostRPC/<Shape>/$<method>`
//!   surface, with `Surface`, `Shape`, `Method` and `Side`, derived from the
//!   upstream protocol fact shape methods for resolved shapes.
//! - `METHODS`: the rows sorted by `Surface`; `METHOD_DIGEST` is the SHA-256
//!   over each row's `|`-joined cells; `METHOD_COUNT` is the row count;
//!   `Find_Method(<Surface>)` and `Method_Known(<Surface>)` binary-search one
//!   row by exact method surface name.
//! - `Dispatch`: one generated `MainThread*Shape` dispatch row with
//!   `Surface`, `Shape` and `Method`; `DISPATCH` holds them sorted by
//!   `Surface`; `DISPATCH_DIGEST`/`DISPATCH_COUNT` cover the table;
//!   `Find_Dispatch(<Surface>)` binary-searches one row by exact method
//!   surface and `Dispatch_Method(<Shape>, <Method>)` binary-searches one row
//!   by shape and method pair.
//! - `Gap`: one explicit `MainThread*Shape` gap row for a resolved shape with
//!   no dispatch rows, with `Surface`, `Shape` and `Reason`
//!   (`EmptyShapeMethods`, `MissingShapeMethods` or `NoDispatchRows`); `GAPS`
//!   holds them sorted by `Surface`; `GAP_DIGEST`/`GAP_COUNT` cover the table;
//!   `Find_Gap(<Surface>)`, `Gap_Shape(<Shape>)` and `Gap_Known(<Surface>)`
//!   binary-search gap rows.
//! - `MUST NOT` be edited by hand: Maintain Codegen Protocol writes this file;
//!   the next Maintain Codegen Protocol run overwrites it (mechanism:
//!   generated output).
//!
//! ## Limits
//!
//! - Covers only `ExtHostRPC/*` surfaces derived from the upstream
//!   `extHost.protocol.ts` shape names and proxy order.
//! - `Side` is derived from the shape prefix (`MainThread`, `ExtHost` or
//!   `Other`); it records ownership metadata, not a dispatch decision.
//! - Method rows exist only for resolved shapes; dispatch rows cover only
//!   `MainThread*Shape` methods. Gap rows record resolved `MainThread*Shape`
//!   rows with no dispatch rows; they do not add handlers or methods.
//!
//! Schema index: this file declares the generated RPC handler table.
```
