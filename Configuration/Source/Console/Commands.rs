//! # Console::Commands: The closed command-form grammar and the `help` table.
//!
//! ## Contract
//!
//! - `Module`: The closed command-form grammar and the `help` table.
//!
//! ## Limits
//!
//! - One leaf of `Console`; the parent module owns the shared contract.

Grammar::Closed_Forms! {
		Observe(
			"state" => "counts for every family",

			"inventory" => "what VSCode exposes (derived facts) vs what Land implements (routes/capabilities/features)",

			"ipc" => "IPC surface: channels, proxies, services, routes",

			"errors" => "tailored error contracts per boundary (id, kind, code, when, recovery), optional exact id",

			"position" => "derived position: derived vs modelled vs implemented per family",

			"exits" => "terminal states: every exit boundary with owner, kind, trigger, code",

			"terminal" => "one terminal state: terminal <id>",

			"capabilities" => "Capability rows (compiled/feature/tokens), optional filter",

			"capability" => "one capability with its rail state, flag and subscription",

			"trees" => "derived source trees: id, element, counts, prefixes (optional filter)",

			"tree" => "one source tree: tree <id>",

			"adapters" => "Adapter rows: id, element, root, gate",

			"adapter" => "one adapter: adapter <id>",

			"candidates" => "Candidate rows: id, subject, kind, status, gate (optional filter)",

			"candidate" => "one candidate: candidate <id>",

			"tools" => "Tool rows: id, digest, reads, writes, gate",

			"tool" => "one tool: tool <id>",

			"sessions" => "Session rows: id, started, ended, revision, selection",

			"session" => "one session: session <id>",

			"turns" => "Turn rows: session, seq, side, form, digests (optional session filter)",

			"factkinds" => "FactKind rows: id, node, callee, arg, fields, claimed",

			"mined" => "Mined motif rows: motif, count, modules, sample, claimed",

			"ports" => "Port rows: lifecycle port hooks, contract and attached machine",

			"port" => "one port with its derived machine transitions: port <id>",

			"propose" => "append a Proposed candidate: propose <id> <subject> <kind> <gate>",

			"claim" => "mark a mined motif claimed: claim <motif>",

			"review" => "review worklist: proposed candidates and unclaimed mined motifs",

			"admit" => "admit a candidate: admit <id>",

			"refuse" => "refuse a candidate: refuse <id>",

			"retire" => "retire a candidate: retire <id>",

			"corpus" => "one session's turns as JSONL (redacted corpus export): corpus <session>",

			"replayturns" => "re-execute a recorded session's model turns and compare digests: replayturns <session>",

			"compositions" => "Composition rows",

			"routes" => "Route rows",

			"route" => "one route with its rail state",

			"manifests" => "Manifest rows",

			"manifest" => "expected manifest from rails (included/forbidden)",

			"commands" => "derived VSCode commands (optional substring)",

			"services" => "derived VSCode services",

			"service" => "one service (symbol, side, dependents, module:line)",

			"channels" => "derived VSCode channels",

			"channel" => "one channel (service, side, module:line)",

			"conditions" => "derived VSCode conditions",

			"proxies" => "derived VSCode proxies",

			"proxy" => "one proxy (interface, side, module:line)",

			"schemas" => "derived VSCode declarations",

			"machines" => "Machine transitions",

			"statefamilies" => "StateFamily rows: name, module:line, members (optional filter)",

			"events" => "Event rows: service, name, module:line (optional service filter)",

			"notice" => "claims: element, needs, readiness (optional element filter)",

			"chain" => "the claim chain with readiness",

			"env" => "Env rows: key, profiles, value (optional key filter)",

			"rounds" => "Round rows: round, input digest, state hash, settled",

			"explore" => "poll every claim, then run one round (Round::Advance::Fn)",

			"dispatch" => "run the producer builds the claims say are needed: dispatch [cap]",

			"references" => "Reference rows: id, source, concepts, family (optional family filter)",

			"families" => "every family descriptor: name, title, rows, keys mode",

			"family" => "one family descriptor: family <Name>",

			"reference" => "one Reference row: reference <id>",

			"subscriptions" => "Subscription rows",

			"touches" => "rail touch journal",

			"emulate" => "cfg flags + route rails the build would use",

			"reducers" => "Reducer rows (id, element, kind, reads, writes)",

			"features" => "Feature rows, optional filter",

			"feature" => "one feature with its rails resolved to states",

			"code" => "code mode: chain Console commands with `;`; `abilities` reads the registry dynamically",

			"type" => "one VSCode declaration (members, extends, holes)",

			"aliases" => "capability -> VSCode type aliases used by feature derivation",

			"needs" => "Need rows: tool -> single Use door, reason, gate",

			"uses" => "sealed wrapper modules (the only door to a tool)",

			"walk" => "meaning walk over Schema (type -> members/extends -> types)",

			"selection" => "Selection rows (active composition, destination)",

			"diff" => "rails + manifest + keys drift against the reducer",

			"checks" => "Check rows (id, severity, subject, message)",

			"diagnostics" => "last diagnostics",

			"reductions" => "reducer event journal",

			"reduction" => "reductions for one reducer (seq, digest, touches)",

			"requirement" => "Requirement rows, optional filter",

			"receipts" => "Receipt rows, optional filter",

			"keys" => "Keys rows (derived key space: families + counts)",

			"key" => "keys whose id contains the needle (any family)",

			"eval" => "the value behind a key: Element[/family] or Family/Id",

			"holes" => "unresolved model items: type holes, stub routes, uncompiled capabilities",

			"plans" => "Plan rows",

			"changes" => "Change journal (optional path prefix)",

			"boundary" => "one service boundary: channels, proxies, schemas, holes",

			"decisions" => "decision records (id, kind, subject, gate, why), optional filter",

			"derived" => "derived families and the derivation that owns each",

			"extensions" => "extension points (id, owner, module:line)",

			"keybindings" => "keybindings (command, key, when, platform, module:line), optional command filter",

			"menus" => "menu items (command, group, when, module:line), optional command filter",

			"query" => "query graph views: digests, memo",

			"replay" => "replay inputs and state digest",

			"substitutions" => "substitution records (boundary, contract, impl, verification, retired), optional filter",

			"watch" => "new store rows since the last watch",

			"help" => "this table",

			"quit" => "leave the Console",

			"exit" => "leave the Console",
		),

		Reduce(
			"rails" => "reduce rails for the active selection (writes rails + touches)",

			"select" => "switch the active composition, reduce rails",

			"advance" => "pure machine advance",

			"machine" => "machine add <machine> <from> <event> <to> <guard>",

			"reduce" => "run a registered reducer (Reducer::Run)",

			"cascade" => "run reducers to fixed point in dependency order derived from the Reducer graph",

			"check" => "run the checks, or one check by id: check [id]",
		),

		Write(
			"derive" => "derive Feature rows from capabilities, routes and schemas and write them (Feature::Derive)",

			"gate" => "run the store checks as a landing gate: gate [check-id]",

			"rail" => "write one rail state: rail <id> <On|Off>",
		),

		Code(
			"member" => "one member of a declaration: member <Type>.<Name>",

			"hole" => "typed hole: candidate declarations for a partial name",

			"schema" => "list matching declarations (kind, name, module:line)",

			"meaning" => "what a TypeScript snippet declares and whether VSCode has it",

			"when" => "our own syntax: when(\"flag\") -> rail state + subscription",

			"land" => "our own syntax: Rust items + every when(...) flag resolved",

			"abilities" => "every Console command and code form, read dynamically from the registry",
		),
}
