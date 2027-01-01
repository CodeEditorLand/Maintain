//! # DeriveSkyChannel::SkyChannel::Extract: channel call sites read from syntax
//!
//! ## Contract
//!
//! - `Rust(Text:&str, Path:&str, Events:&[Event::Struct]) ->
//!   Result<Vec<Emit::ProjectEmit>, Vec<String>>`: parses one Rust module and
//!   returns every call whose callee is `Emit*`/`emit`/`emit_str` (channel is
//!   the first argument), `emit_to` (the target is the first argument and the
//!   channel is the second argument), `LogSkyEmit` (channel is the second
//!   argument) or `SendNotification::Fn`/`RelayToSky::Fn` (channel is the
//!   second argument), an `Emit*` helper whose first argument does not resolve
//!   to a wire and whose second argument does (the `EmitSky(handle, channel,
//!   payload)` shape), or a `LogSkyEmit` whose channel is a tuple-destructured
//!   binding (`let (Channel, Payload) = Helper(...)` where `Helper` is a
//!   function in the same module returning a tuple whose first element
//!   resolves, or an `Option`/`Result` of that tuple through `Some`/`Ok`,
//!   `match`, block or `?`), whose channel resolves to a `sky://` wire: a
//!   string literal, a `SkyEvent::Enum::<Variant>.AsStr()` path resolved
//!   through `Events` (optionally wrapped in `.to_string()`/`.to_owned()`), a
//!   local `let` binding or a module-level `const` to one of those, a local
//!   function's tuple first element (or the first element of a tuple
//!   expression), a `match` expression whose every arm resolves to a `sky://`
//!   wire (each arm's wire is recorded), or a `format!` whose template starts
//!   with `sky://` and whose literal prefix before the first `{` matches one or
//!   more `Events` wires (each matching wire is recorded, narrowed to the
//!   suffix literals named in the module when any match), in source order.
//! - `Rust` ignores a module whose leading doc header carries `//! ## Legacy`
//!   (an unreachable legacy handler is not provenance) and records a
//!   module-level `const EVENT` whose initializer resolves to a `sky://` wire
//!   as one emit row for that file.
//! - `Rust` narrows a `format!` channel prefix to the suffix literals named in
//!   the same module (doc comments included) when at least one names an
//!   `Events` wire suffix, and otherwise falls back to every `Events` wire
//!   sharing the prefix.
//! - `Legacy(Text:&str) -> bool` reports whether a module's leading doc header
//!   carries `//! ## Legacy`; `Rust`, `Helpers` and the generator's
//!   `SendUserInterfaceRequest` scan use it to exclude legacy modules.
//! - `Helpers(Text:&str, Path:&str) -> Result<Vec<Helper>, Vec<String>>`:
//!   parses one Rust module and returns every `...::<Module>::Fn` path
//!   reference with at least two module segments (a call callee or a
//!   function-pointer table entry), in source order; it descends into macro
//!   token groups whose tokens parse as a block or match arms.
//! - `Resolve(Emits:&[Emit::ProjectEmit], Helpers:&[Helper]) -> Vec<Emit::ProjectEmit>`:
//!   adds one emit row per helper reference whose module path suffix (at least
//!   two segments, longest suffix first) matches the module path of a scanned
//!   file that emits a wire, so the live caller file is recorded in
//!   `EmittedFrom`.
//! - `TypeScript(Text:&str, Path:&str, Events:&[Event::Struct]) ->
//!   Result<Vec<Listen::ProjectListen>, Vec<String>>`: parses one TypeScript module
//!   and returns every `listen`/`Register` call with a `sky://` string literal
//!   plus every `SkyEvent.<Variant>` member resolved through `Events`, in
//!   source order.
//! - `Join(Emits:&[Emit::ProjectEmit], Listens:&[Listen::ProjectListen]) ->
//!   Vec<Channel::ProjectChannelRow>`: folds both sides into one row per channel, in
//!   wire-name order (`BBTreeMap`), keeping the emitter files in input order
//!   and listing each emitting file once.
//! - `MUST` match the callee by its identifier, never by a substring of the
//!   file text (mechanism: `syn` and OXC visitors).
//! - `MUST` ignore comments and string contents that are not call arguments
//!   (mechanism: the parsed AST has no comments and only typed arguments).
//! - Refuses a source that does not parse with `Err(Vec<String>)` prefixed with
//!   `Path` (mechanism: `syn::parse_file` and `Editor::Parse::Fn::Fn`).
//!
//! ## Limits
//!
//! - `Rust` recognises a callee path by its last segment; a macro or a function
//!   pointer that emits the channel is invisible.
//! - `Rust` accepts a method call (`self.emit(...)`, `handle.emit_to(...)`) and
//!   a free/path call (`Host.EmitToRenderer(...)`), not a call whose argument
//!   is a parameter passed into the function; `emit_to` is read with its target
//!   at index 0 and its channel at index 1 (a UFCS `Emitter::emit_to(&handle,
//!   target, channel, payload)` call has its channel at index 2), and
//!   `LogSkyEmit`, `SendNotification::Fn` and `RelayToSky::Fn` are the other
//!   wrappers whose channel argument is read.
//! - `Rust` reads only the literal text before the first `{` of a `format!`
//!   template; it does not evaluate the arguments, so a suffix that picks one
//!   concrete event records every `Events` wire sharing the prefix, and a
//!   template whose prefix is exactly `sky://` is ignored.
//! - `Rust` resolves `SkyEvent::Enum::<Variant>` only when `Events` carries the
//!   variant; an unknown variant yields no emit row rather than a guess.
//! - `Rust` resolves an `Emit*` helper's channel at argument index 1 only when
//!   argument index 0 does not resolve to a `sky://` wire; a helper whose
//!   channel sits at a later index, or whose arguments are reordered, is
//!   invisible.
//! - `Rust` resolves a tuple-returning helper only when it is defined in the
//!   same module, returns a tuple as the block's last expression, and its first
//!   element is one of the forms above; a helper in another module or one that
//!   returns a named struct or binds the tuple before returning is invisible.
//! - `Rust` narrows a `format!` suffix only from string literals in the same
//!   module; a suffix supplied only by a caller or built at run time is not
//!   recovered (the fallback covers a module with no matching suffix literal),
//!   and a suffix literal named only in a doc comment counts as a candidate.
//! - `Rust` tracks a local `let` binding only inside the block that declares
//!   it, and does not follow a rebinding or a mutation. A `const` is resolved
//!   by its initializer across the whole file, but only when that initializer
//!   itself resolves to a literal, an event-table variant, a `format!` template
//!   or another resolvable `const`; a `const` built by a call or a macro other
//!   than `format!` is invisible. A `match` expression is resolved only when
//!   every arm's body resolves to a `sky://` target; an arm with a guard, a
//!   block or a non-`sky://` body is skipped, so a match mixing sky and non-sky
//!   arms records only the sky arms.
//! - `Rust` descends into macro tokens: the whole invocation token stream and
//!   each token group are tried as a block, a match-arm list or a parenthesized
//!   expression list (`Compositional::Trigger!`, `Compositional::Lookup!`,
//!   `effect!`, `assert_eq!`, `assert!`), so an emit call nested in an
//!   expression macro's argument list is read with the enclosing local `let`
//!   bindings still in scope. A group whose DSL tokens parse as none of those
//!   is descended token by token and its non-Rust tokens are skipped, so a call
//!   written in a wholly non-Rust macro grammar can still be missed.
//! - `TypeScript` resolves `SkyEvent.<Variant>` only when `Events` carries the
//!   variant; an unknown variant yields no listener row rather than a guess.
//! - `TypeScript` does not follow aliases (`const E = SkyEvent`) or computed
//!   member access (`SkyEvent[Name]`).
//! - `Helpers` resolves a `::Fn` reference only against the scanned files'
//!   module paths (the path after `Configuration/Source/`, without `.rs`, with
//!   `::` separators); a reference with fewer than two module segments, to a
//!   module outside the scanned tree or to a module with no emit is invisible.
//!   `Resolve` treats every matching path reference as a possible call,
//!   including a function-pointer table entry or a path that never executes; it
//!   does not evaluate conditions or call graphs.
//! - `Join` does not prove a listener is installed; a syntactic use is the
//!   evidence it records.
//!
//! Cohesive mechanism: the two visitors, `MacroTokens` and `Join` are one
//! derivation of the channel set from its call sites; the private `Emitter`,
//! `Notify`, `Target`, `Resolve`, `Format`, `Visit_Group`, `CallName`,
//! `FirstArgument` and `Event` helpers serve those passes alone.
//! `Collect_Tuples` resolves the tuple-returning helper bindings
//! `Resolve_Expression` reads; `Helpers`, `HelperMacroTokens`, `Resolve`,
//! `Module_Key` and `Common_Suffix` read and resolve live helper callers.

#[path = "Extract/DomMirror.rs"]
pub mod DomMirror;

#[path = "Extract/Emit.rs"]
pub mod Emit;

#[path = "Extract/Helper.rs"]
pub mod Helper;

#[path = "Extract/Join.rs"]
pub mod Join;

#[path = "Extract/Listen.rs"]
pub mod Listen;
