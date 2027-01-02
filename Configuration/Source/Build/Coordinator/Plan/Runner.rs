//! # Build::Coordinator::Plan::Runner: stage body run on a blocking worker thread

/// A stage body: run one stage invocation on a blocking worker thread and
/// return its detail (`Ok`) or its error message (`Err`).
pub type Type =
	Arc<dyn Fn(&Invocation) -> Result<String, String> + Send + Sync + 'static>;

use std::sync::Arc;

use crate::Build::Coordinator::Plan::Invocation::Struct as Invocation;
