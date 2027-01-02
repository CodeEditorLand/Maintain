//! # Provenance::Digest: deterministic SHA-256 of files, trees, globs and declared rows
//!
//! ## Contract
//!
//! - `Tree::File::Fn(Path) -> (SHA256, Bytes)`: SHA-256 of the raw file bytes.
//! - `Tree::Directory::Fn(Dir) -> (SHA256, Bytes)`: SHA-256 over the sorted
//!   `<relative-path> NUL <file-sha256> LF` rows of every file below `Dir`;
//!   `Bytes` is the total file-byte count.
//! - `Tree::Glob::Fn(Root, Pattern) -> (SHA256, Bytes)`: the same canonical rows over
//!   every file matching `Pattern`, relative to `Root`; empty when nothing
//!   matches.
//! - `Declared::Input::Fn(Root, Declared)` / `Declared::Output::Fn(Root, Declared)`: classify and digest
//!   one ledger input/output. `Declared::Inputs::Fn(Root, Declared)` returns the same input
//!   rows for a declared list in declaration order. Inputs are `File`,
//!   `Directory`, `Glob`, `Missing` or `Symbolic`; outputs are `File`,
//!   `Directory`, `Section`, `Missing` and carry their `CheckedIn`/`BuildOnly`
//!   policy.
//! - `Declared::Input_With::Fn` / `Declared::Output_With::Fn` and
//!   `Certificate::Fresh_Certificate_With::Fn` /
//!   `Certificate::Resolve_Certificate_Row_With::Fn` accept one caller-owned
//!   `Store::Derived::Read::Snapshot` so an operation verifies every derived
//!   section through one read transaction; `Declared::Inputs_Digest::Fn`,
//!   `Declared::Outputs::Fn`, `Declared::Outputs_Current::Fn`,
//!   `Certificate::Fresh_Certificate::Fn` and
//!   `Certificate::Resolve_Certificate_Row::Fn` open one snapshot per call when a derived
//!   section is named.
//! - `Declared::Outputs::Fn(Root, Declared)` records one `Output` row per declared
//!   output in declaration order; a missing declared output carries an empty
//!   digest so a partial or absent regeneration is recorded as missing instead
//!   of being omitted. `Declared::Outputs_Current::Fn` returns `Missing` when the
//!   recorded list is empty or any recorded output is missing.
//! - `Section::Bytes::Fn(Root, Path, Snapshot)` is the canonical bytes encoder for
//!   `Target/Knowledge.redb#<Section>` selectors (derived row text, typed
//!   family-table JSON rows, upstream facts and build-plan rows); the section
//!   digest hashes exactly those bytes. `Section::Read_Stage::Fn(Root, Output)`
//!   returns the canonical bytes for a recorded section output row, and
//!   `Section::Restore_Stage::Fn(Root, Output, Bytes)` restores one
//!   `Target/Knowledge.redb#Derived<Kind>` output from verified cache bytes by
//!   decoding the canonical rows, requiring an exact re-encode round-trip,
//!   replacing the typed kind through `Store::Derived::Replace` and re-reading
//!   the section digest; any mismatch refuses the restore so the stage
//!   re-derives. Other section selectors stay local-verified.
//! - `Declared::Clean::Fn(Declared)`: the canonical declared-input path: trimmed, with a
//!   trailing ` (annotation)` description removed. Both `Declared::Input::Fn` (which records
//!   the cleaned path in the manifest) and `Provenance::Check` (which compares
//!   declared inputs with recorded rows) use this one function so ledger
//!   annotations stay metadata and never become part of the input identity.
//! - `MUST NOT` invent a digest for a symbolic input.
//!
//! ## Limits
//!
//! - The tree/glob/file digest algorithms are owned by `Hosted::Digest::Tree`;
//!   this module only classifies ledger declarations and delegates. Walks
//!   regular files only: symbolic links are skipped, build/cache directories
//!   (`Target`, `target`, `node_modules`, `.git`, `bin`, `obj`, `dist`, `out`)
//!   are pruned, and rows are sorted by forward-slashed relative path.
//!
//! ## Hierarchy
//!
//! - `Tree`: `File`, `Directory` and `Glob` tree-digest wrappers.
//! - `Section`: `Bytes` (canonical section encoder), `Digest` (section digest),
//!   `Family_Table`, `JSON_Rows`, `Encode_Derived_Row`, `Decode_Derived_Rows`,
//!   `Read_Stage`, `Restore_Stage`, `Derived_Path` and
//!   `Open_Derived_Snapshot`.
//! - `Declared`: `Clean`, `Pathish`, `Symbolic`, `Missing`, `Input`, `Inputs`,
//!   `Input_With`, `Output`, `Output_With`, `Inputs_Digest`, `Outputs` and
//!   `Outputs_Current`.
//! - `Certificate`: `Fresh_Certificate`, `Fresh_Certificate_With`,
//!   `Resolve_Certificate_Row`, `Resolve_Certificate_Row_With`,
//!   `Fresh_Certificate_Session`, `Certificate_Digests`,
//!   `Certificate_Uses_Derived` and `Resolve_Certificate_Digest`.
//! - `Session`: the memoized `Struct` with `New`, `Root`, `Lock`,
//!   `Certificate_Row_Path`, the `Digests` category (`File_Digest`,
//!   `Directory_Digest`, `Glob_Digest`, `Section_Digest`), the `Declared`
//!   category (`Input`, `Compute_Input`, `Output`, `Compute_Output`) and the
//!   `Certificate` category (`Knowledge_DCE_Digests`,
//!   `Certificate_Uses_Knowledge_DCE`, `Certificate_Row`,
//!   `Compute_Certificate_Row`, `Certificate_Row_State`,
//!   `Certificate_Section_Root`).
//! - `Configuration`: `Configuration_Digest` and `Cache_Location`.
//! - `Test`: helper leaves and one leaf per unit test.
//!
//! Every free function is a nameless `Fn` leaf; `Session` methods keep their
//! method names on the nameless `Struct` type. All paths are relative to
//! `Provenance::Digest`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Tree;

pub mod Section;

pub mod Declared;

pub mod Certificate;

pub mod Session;

pub mod Configuration;

#[cfg(test)]
mod Test;
