//! # Repository::Upkeep::Commit::Save::Remote::Pull: Fetch the upstream and fast-forward to it, or report why not.

/// Fetch the upstream and fast-forward to it, or report why not.
pub(crate) fn Fn(Handle:&git2::Repository, Remote:&str, Branch:&str) {
	match crate::Repository::RemoteAccess::Access::Remote::Fetch::Fn(
		Handle,
		Remote,
		&[Branch],
		git2::AutotagOption::Unspecified,
	) {
		Ok(()) => {},

		Err(Cause) => {
			Report::Warn(
				&Handle.path().display().to_string(),
				Word::Upstream,
				&Cause,
			);

			return;
		},
	}

	let Tracked = format!("refs/remotes/{}/{}", Remote, Branch);

	let Wanted =
		M!(Take_Ok_Or(Handle.refname_to_id(&Tracked), Found, _, return));

	let Current = M!(Take_Ok_Or(Handle.head(), Found, _, return));

	let Head = M!(Take_Ok_Or(Current.peel_to_commit(), Found, _, return));

	if Wanted == Head.id() {
		Report::Detail(Word::Upstream, &[Remote, Branch, "current"]);

		return;
	}

	if !Handle.graph_descendant_of(Wanted, Head.id()).unwrap_or(false) {
		Report::Warn(
			&Handle.path().display().to_string(),
			Word::Behind,
			"diverged from upstream - left alone",
		);

		return;
	}

	let Name = match Current.name() {
		Ok(Found) => Found.to_string(),

		Err(_) => return,
	};

	match Handle.reference(&Name, Wanted, true, "Save") {
		Ok(_) => {},

		Err(Cause) => {
			Report::Warn(
				&Handle.path().display().to_string(),
				Word::Upstream,
				&format!("fast-forward {}: {}", Name, Cause),
			);

			return;
		},
	}

	let mut Options = git2::build::CheckoutBuilder::new();

	Options.safe();

	match Handle.checkout_head(Some(&mut Options)) {
		Ok(()) => {
			Report::Detail(Word::Upstream, &[Remote, Branch, "fast-forwarded"]);
		},

		Err(Cause) => {
			Report::Warn(
				&Handle.path().display().to_string(),
				Word::Upstream,
				&format!("checkout: {} - branch moved, work tree not", Cause),
			);
		},
	}
}

use std::{env, fs, path::Path};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Report;
