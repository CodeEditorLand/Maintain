//! # Transfer::Copy::Plan::Build: Read both trees and record which files differ.

/// Read both trees and record which files differ.
pub(crate) fn Fn(Source:&Path, Destination:&Path) -> ErrorResultType<TransferTransfer> {

	let mut Request = Request::Fn(Source.to_path_buf());

	// The transfer carries what the source tree shows of itself, so the walk
	// reads the source's own ignore rules.
	Request.Respect = Respect::Ignore;

	let Found = Crawl::Fn(&Request, |_:&Entry| true, |Entry:&Entry| Entry.File);

	let mut Paths:Vec<(std::path::PathBuf, std::path::PathBuf)> =
		Vec::with_capacity(Found.Paths.len());

	for At in Found.Paths {
		let Relative = match At.strip_prefix(Source) {
			Ok(Each) => Each.to_path_buf(),

			Err(_) => continue,
		};

		Paths.push((At, Relative));
	}

	let Equal = Pool::Ordered::Fn::Fn(&Paths, |(At, Relative)| {
		crate::Copy::Plan::Same::Fn(At, &Destination.join(Relative))
	})?;

	let mut Files:Vec<File::TransferFile> = Vec::with_capacity(Paths.len());

	for ((At, Relative), Same) in Paths.into_iter().zip(Equal) {
		Files.push(File::TransferFile { Path:At, Relative, Same });
	}

	Files.sort_by(|Left, Right| Left.Relative.cmp(&Right.Relative));

	Ok(TransferTransfer {
		Destination:Destination.to_path_buf(),
		Files,
		Source:Source.to_path_buf(),
	})
}

use std::{
	io,
	path::Path,
};

use prun::Crawl::{
	self,
	Entry::Struct as Entry,
	Request::{
		Respect,
		Struct as Request,
	},
};

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Runtime::Pool;

use crate::{
	File,
	TransferTransfer,
};
