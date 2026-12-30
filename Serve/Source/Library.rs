//! # Serve: the read-only static HTTP host for a browser-shell Rest tree
//!
//! ## Contract
//!
//! - `Command::Fn(Root, Host, Port, Arguments) -> Type<()>`: the `Maintain
//!   Serve` verb. `Root` defaults to the current directory; `Host`/`Port`
//!   override the values parsed from `Arguments` (`--host`/`-H`/`--host=`,
//!   `--port`/`-p`/`--port=`), so the packaged launcher can pass the Rest
//!   server flags a browser-shell smoke uses.
//! - `MapPath::Fn(Pathname) -> Vec<Candidate>`: maps one request pathname to
//!   candidate files under `Host/` or the Rest tree, in order. `/` maps to
//!   `Host/index.html`; `/Static/Application/vs/*` and the bare `/vs/*` alias
//!   map to `Tree/out/vs/*`; the
//!   `/Static/Application/{extensions,node_modules,node_modules.asar,
//!   resources}/*` trees and root manifests map to `Tree/*`; every other
//!   `/Static/*` path and the `Worker`, `RestBundle`, `_astro`, `Bundled`,
//!   `Favicon`, `Isolation` and `Telemetry` assets map to `Host/*`, except
//!   `/Static/node_modules*`, `/Static/extensions/*` and
//!   `/Static/extensions.manifest.json`, which map to `Tree/*`; other paths try
//!   `Host/*` then `Tree/*`.
//! - `MIME::Media_Type(Extension) -> &'static str`: the response media type.
//!   `Hosted::MIME::FromExtension` is the shared table; the browser host keeps
//!   its `text/javascript` and `application/xml; charset=utf-8` spellings as
//!   explicit overrides and falls back to `application/octet-stream`.
//! - `Server::Fn(Root, Host, Port)`: serves only GET and HEAD, refuses path
//!   traversal outside the selected base, answers 400/404/405 for malformed,
//!   missing and unsupported requests, and falls back to `Host/index.html` for
//!   extensionless page routes. Internal paths (`/serve.js`, `/Host/*`,
//!   `/out/*`, `/rewrite/*` and the staged launcher directory `/Serve/*`) are
//!   refused with 404.
//! - `Launcher::Stage(Rest_Tree, Maintain_Binary)`: stages the packaged browser
//!   host entry. The Maintain binary is copied into the non-served `<Rest
//!   tree>/Serve/` directory and `<Rest tree>/serve.js` is a thin launcher that
//!   runs `Maintain Serve --Root <Rest tree> -- <arguments>`.
//!
//! ## Limits
//!
//! - Read-only static host: it does not implement the VS Code server API,
//!   WebSocket upgrade, authentication or server data directory. Those belong
//!   to the `Product=Server` tree's `serve.js` (`out/server-main.js`).
//! - Serves one connection at a time on the accepting thread (the Node host
//!   accepted concurrent sockets); each response closes its connection.
//! - Symlinks are followed by `stat`, matching the Node host's `statSync`;
//!   containment is checked on the lexical path text.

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

pub mod Command;

pub mod Launcher;

pub mod MapPath;

pub mod MIME;

pub mod ParseArgument;

pub mod Pathname;

pub mod Request;

pub mod Resolve;

pub mod Response;

pub mod Server;

#[cfg(test)]
pub mod Tests;
