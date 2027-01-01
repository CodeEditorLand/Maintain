//! # Transfer::Copy::Plan::Show: Render one transfer plan as the lines the verb prints.

/// Render one transfer plan as the lines the verb prints.
pub(crate) fn Fn(Plan:&TransferTransfer) {

	println!(
		"transfer\t{}\t{}",

		Plan.Source.display(),

		Plan.Destination.display()
	);

	for Each in &Plan.Files {
		println!(
			"  {}\t{}",

			(match Each.Same {
				true => "same",

				false => "copy",
			}),

			Each.Relative.display()
		);
	}

	println!("total\t{}", Plan.Files.len());
}

use std::io;

use prun::Crawl::Request::Respect;

use crate::TransferTransfer;
