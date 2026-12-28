//! # Test::Repository::Absorb::Cases::moves_the_store_and_leaves_a_working_pointer: Assert one absorb moves the store, writes a working pointer and is a

/// Assert one absorb moves the store, writes a working pointer and is a
/// no-op the second time.
#[test]
fn Fn() {

	let At = crate::Support::Scratch::Fn("absorb");

	let Handle = crate::Support::Opened::Fn(&At);

	// The submodule: a real repository, with its own `.git` directory, which is
	// exactly the layout the verb exists to repair.
	let Sub = At.join("Sub");

	fs::create_dir_all(&Sub).expect("sub");

	let Inner = crate::Support::Opened::Fn(&Sub);

	crate::Support::Commit::Fn(&Sub, &Inner, "S.txt", "s\n", "sub base");

	let Head =
		Inner.head().expect("head").peel_to_commit().expect("commit").id();

	fs::write(
		At.join(".gitmodules"),

		"[submodule \"Sub\"]\n\tpath = Sub\n\turl = ./Sub\n",
	)
	.expect("gitmodules");

	{
		let mut Index = Handle.index().expect("index");

		Index.add_path(Path::new(".gitmodules")).expect("add modules");

		Index
			.add(&git2::IndexEntry {
				ctime:git2::IndexTime::new(0, 0),

				dev:0,

				file_size:0,

				flags:0,

				flags_extended:0,

				gid:0,

				id:Head,

				ino:0,

				mode:0o160000,

				mtime:git2::IndexTime::new(0, 0),

				path:b"Sub".to_vec(),

				uid:0,
			})
			.expect("add gitlink");

		Index.write().expect("write index");
	}

	let Tree = Handle.index().expect("index").write_tree().expect("tree");

	let Object = Handle.find_tree(Tree).expect("find tree");

	let Signature = Handle.signature().expect("signature");

	let Parent = Handle.head().ok().and_then(|Each| Each.peel_to_commit().ok());

	let Parents:Vec<&git2::Commit> = Parent.iter().collect();

	Handle
		.commit(
			Some("HEAD"),

			&Signature,

			&Signature,

			"submodule",

			&Object,

			&Parents,
		)
		.expect("commit");

	let Target =
		LibraryMaintain::Repository::Read::Locate::Open::Fn(&At).expect("open");

	let Report =
		LibraryMaintain::Repository::Gitlink::Sync::Absorb::Fn(&Target, false)
			.expect("absorb");

	assert!(Report.contains("absorbed 1"), "{}", Report);

	assert!(At.join("Sub/.git").is_file(), "the submodule now points");

	assert!(At.join(".git/modules/Sub").is_dir(), "the store moved");

	let Reopened = git2::Repository::open(Sub.clone()).expect("reopen");

	assert_eq!(
		Reopened.path().canonicalize().expect("canonical store"),

		At.join(".git/modules/Sub").canonicalize().expect("canonical store"),

		"the pointer resolves to the moved store"
	);

	assert_eq!(
		Reopened
			.workdir()
			.map(|Each| Each.canonicalize().expect("canonical work tree")),

		Some(Sub.canonicalize().expect("canonical work tree")),

		"the moved store knows its work tree"
	);

	let Again =
		LibraryMaintain::Repository::Gitlink::Sync::Absorb::Fn(&Target, false)
			.expect("absorb again");

	assert!(Again.contains("absorbed 0"), "{}", Again);

	assert!(Again.contains("1 already"), "{}", Again);

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	path::{Path, PathBuf},
};
