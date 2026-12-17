//! # Maintain::Uses: sealed doors for tools the REPL declares a Need for
//!
//! ## What this is
//!
//! `StoreNotice::Use!` declarations naming the external tools Maintain may
//! call (`ast-grep` / `ast_grep`); the macro seals each name behind a door so
//! the REPL's `Need` resolves to a declared tool only.
//!
//! ## What it refuses
//!
//! - Any tool name not declared here: no door exists for it, so the `Need`
//!   cannot be opened.

StoreNotice::Use!("Use_ast_grep" => "ast-grep", "ast_grep");
