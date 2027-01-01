//! # Test::Documentation::Documentation::Publish::PublishHeaderCachePolicy: PublishHeaderCachePolicy

#[test]
fn PublishHeaderCachePolicy() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn("documentation-publish-header-policy");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	Hosted::Stage::Reset();

	let Target =
		crate::Support::Land::Element(&At, "Water", "pub fn water() {}\n");

	let Policy_Text = Policy::Fn(&At).expect("policy text");

	assert!(Policy_Text.contains(Cache_Policy::HTML_Cache_Control));

	assert!(Policy_Text.contains(Cache_Policy::Immutable_Cache_Control));

	for Path in Cache_Policy::Immutable_Paths {
		assert!(Policy_Text.contains(Path));
	}

	let Parsed =
		Cache_Policy::From_Headers(&Policy_Text).expect("cache policy");

	assert_eq!(Parsed.HTML, Cache_Policy::HTML_Cache_Control);

	assert_eq!(Parsed.Immutable, Cache_Policy::Immutable_Cache_Control);

	assert_eq!(Parsed.Immutable_Paths.len(), 2);

	let CRLF = Policy_Text.replace("\n", "\r\n");

	assert_eq!(Cache_Policy::From_Headers(&CRLF).expect("crlf policy"), Parsed);

	assert!(Cache_Policy::From_Headers("/*\n  stale\n").is_err());

	assert!(Cache_Policy::From_Headers("  X-Test: one\n").is_err());

	assert!(
		Cache_Policy::From_Headers(&Policy_Text.replace(
			"  Cache-Control: public, max-age=31536000, immutable",
			"  cache-control: public, max-age=31536000, immutable",
		))
		.is_ok()
	);

	assert!(
		Cache_Policy::From_Headers(&Policy_Text.replace(
			"  Cache-Control: public, max-age=0, must-revalidate",
			"  cache-control: public, max-age=0, must-revalidate",
		))
		.is_ok()
	);

	assert!(
		Cache_Policy::From_Headers(
			&Policy_Text.replace(Cache_Policy::Immutable_Cache_Control, "")
		)
		.is_err()
	);

	assert!(
		Cache_Policy::From_Headers(
			&Policy_Text.replace("/search.index/*", "/other/*")
		)
		.is_err()
	);

	assert!(Cache_Policy::From_Headers(&Policy_Text.replace(
		"Content-Security-Policy: frame-ancestors https://editor.land https://*.editor.land",
		"",
	))
	.is_err());

	assert!(
		Cache_Policy::From_Headers(
			&Policy_Text.replace("  ! Cache-Control\n", "")
		)
		.is_err()
	);

	assert!(
		Cache_Policy::From_Headers(
			&Policy_Text.replace("  ! Cache-Control\n", "  ! cache-control\n")
		)
		.is_err()
	);

	assert!(
		Cache_Policy::From_Headers(
			&Policy_Text.replace("  ! Cache-Control\n", "  ! CACHE-CONTROL\n")
		)
		.is_err()
	);

	assert!(Cache_Policy::From_Headers(&Policy_Text.replace(
		"Cache-Control: public, max-age=0, must-revalidate",
		"Cache-Control: public, max-age=0, must-revalidate\n  Cache-Control: no-store",
	))
	.is_err());

	assert!(Cache_Policy::From_Headers(&Policy_Text.replace(
		"  Cache-Control: public, max-age=31536000, immutable",
		"  Cache-Control: public, max-age=31536000, immutable\n  Cache-Control: public, max-age=31536000, immutable",
	))
	.is_err());

	assert!(
		Cache_Policy::From_Headers(&Policy_Text.replace(
			"  Cache-Control: public, max-age=0, must-revalidate",
			"  ! Cache-Control\n  Cache-Control: public, max-age=0, must-revalidate",
		))
		.is_err()
	);

	assert!(
		Cache_Policy::From_Headers(&Policy_Text.replace(
			"  Cache-Control: public, max-age=0, must-revalidate",
			"  ! cache-control\n  Cache-Control: public, max-age=0, must-revalidate",
		))
		.is_err()
	);

	assert!(
		Cache_Policy::From_Headers(&Policy_Text.replace(
			"  Cache-Control: public, max-age=0, must-revalidate",
			"  ! CACHE-CONTROL\n  Cache-Control: public, max-age=0, must-revalidate",
		))
		.is_err()
	);

	assert!(
		Cache_Policy::From_Headers(&format!(
			"{Policy_Text}\n/*\n  Cache-Control: no-store\n"
		))
		.is_err()
	);

	assert!(
		Cache_Policy::From_Headers(&format!(
			"{Policy_Text}\n/assets/*\n  Cache-Control: no-store\n"
		))
		.is_err()
	);

	assert!(
		Cache_Policy::From_Headers(&Policy_Text.replace(
			"  Cache-Control: public, max-age=0, must-revalidate",
			"  cache-control: no-store",
		))
		.is_err()
	);

	assert!(
		Cache_Policy::From_Headers(&Policy_Text.replace(
			"  Cache-Control: public, max-age=0, must-revalidate",
			"  Cache-Control: public, max-age=31536000, immutable",
		))
		.is_err()
	);

	assert!(Cache_Policy::From_Headers(&format!(
		"{Policy_Text}\n/static.files/*\n  ! Cache-Control\n  Cache-Control: public, max-age=31536000, immutable\n"
	))
	.is_err());

	assert!(
		Cache_Policy::From_Headers(&format!(
			"{Policy_Text}\n/assets/*\n  cache-control: no-store\n"
		))
		.is_err()
	);

	assert!(
		Cache_Policy::From_Headers(&format!(
			"{Policy_Text}\n/assets/*\n  Cache-Control:\n"
		))
		.is_err()
	);

	assert!(
		Cache_Policy::From_Headers(&format!(
			"{Policy_Text}\n/assets/*\n  X-Test: one\n"
		))
		.is_ok()
	);

	assert!(
		Cache_Policy::From_Headers(&format!(
			"{Policy_Text}\n/assets/*\n  ! Cache-Control\n"
		))
		.is_err()
	);

	assert!(
		Cache_Policy::From_Headers(&format!(
			"{Policy_Text}\n/assets/*\n  ! cache-control\n"
		))
		.is_err()
	);

	assert!(
		Cache_Policy::From_Headers(&format!(
			"{Policy_Text}\n/assets/*\n  ! CACHE-CONTROL\n"
		))
		.is_err()
	);

	Host::Validate("aggregate", &Host::Fn("aggregate"))
		.expect("aggregate host");

	Host::Validate("Water", &Host::Fn("Water")).expect("water host");

	Host::Validate("Mountain", &Host::Fn("Mountain")).expect("mountain host");

	Host::Validate("Common", &Host::Fn("Common")).expect("common host");

	assert!(
		Host::Validate(
			"Water",
			"https://rust.documentation.mountain.editor.land/"
		)
		.is_err()
	);

	assert!(
		Host::Validate("Water", "http://rust.documentation.water.editor.land/")
			.is_err()
	);

	assert!(
		Host::Validate("Water", "https://rust.documentation.water.editor.land")
			.is_err()
	);

	assert!(
		Host::Validate(
			"Water",
			"https://rust.documentation.WATER.editor.land/"
		)
		.is_err()
	);

	assert!(
		Host::Validate(
			"aggregate",
			"https://rust.documentation.editor.land/extra"
		)
		.is_err()
	);

	assert!(
		Host::Validate(
			"Water.Source",
			"https://rust.documentation.water.source.editor.land/"
		)
		.is_err()
	);

	assert!(
		Host::Validate("", "https://rust.documentation.editor.land/").is_err()
	);

	assert!(
		Host::Validate(
			"Water/Source",
			"https://rust.documentation.water/source.editor.land/"
		)
		.is_err()
	);

	assert!(
		Host::Validate(
			"Water",
			"https://rust.documentation.water.editor.land/ "
		)
		.is_err()
	);

	assert!(
		Host::Validate(
			"Water",
			"https://rust.documentation.water.editor.land.evil/"
		)
		.is_err()
	);

	Host::Validate("Water-Source", &Host::Fn("Water-Source"))
		.expect("hyphen host");

	Host::Validate("Water_Source", &Host::Fn("Water_Source"))
		.expect("underscore host");

	Header::Fn(&At, &Target.Directory).expect("write headers");

	let Doc = Target.Directory.join(Tree::Path).join("doc");

	fs::write(Doc.join("index.html"), "<p>water</p>").expect("index");

	let Manifest = Publish::Manifest::Fn(&At, &Target).expect("manifest");

	let Invalid_Target = Scope::Struct {
		Name: "Water.Source".to_string(),

		Directory: Target.Directory.clone(),
	};

	assert!(Publish::Manifest::Fn(&At, &Invalid_Target).is_err());

	assert_eq!(Manifest.Cache_Policy, Parsed);

	let mut Changed_Policy = Manifest.clone();

	Changed_Policy.Cache_Policy.HTML = "public, max-age=60".to_string();

	assert_ne!(
		Publish::Manifest::Cache_Key(&Changed_Policy),
		Manifest.Cache_Key
	);

	assert_eq!(
		Manifest.Base_URL,
		"https://rust.documentation.water.editor.land/"
	);

	assert_eq!(Manifest.Files.len(), 2);

	Publish::Verify::Fn(&At, &Target, None).expect("verify");

	let Artifact_Directory = Doc.join("doc-cache");

	fs::create_dir_all(&Artifact_Directory).expect("artifact directory");

	fs::write(Artifact_Directory.join("entry"), "cache")
		.expect("artifact file");

	let Artifact =
		Publish::Verify::Fn(&At, &Target, None).expect_err("cache artifact");

	assert!(Artifact.contains("cache artifact in publish tree"), "{Artifact}");

	fs::remove_dir_all(&Artifact_Directory).expect("remove artifact");

	let Land_Cache = Doc.join(".land-cache");

	fs::create_dir_all(&Land_Cache).expect("land cache directory");

	fs::write(Land_Cache.join("entry"), "cache").expect("land cache file");

	let Land_Cache_Error = Publish::Verify::Fn(&At, &Target, None)
		.expect_err("land cache artifact");

	assert!(
		Land_Cache_Error.contains("cache artifact in publish tree"),
		"{Land_Cache_Error}"
	);

	fs::remove_dir_all(&Land_Cache).expect("remove land cache");

	assert!(Publish::Cache::Record(&At, &Manifest));

	let Expected = Publish::Cache::Expected(&At, "Water").expect("recorded");

	assert_eq!(Expected.Cache_Policy, Manifest.Cache_Policy);

	let mut Tampered_Expected = Expected.clone();

	Tampered_Expected.Cache_Policy.HTML = "public, max-age=60".to_string();

	assert!(
		Publish::Verify::Fn(&At, &Target, Some(&Tampered_Expected)).is_err()
	);

	let mut Tampered_Immutable = Expected.clone();

	Tampered_Immutable.Cache_Policy.Immutable =
		"public, max-age=60".to_string();

	assert!(
		Publish::Verify::Fn(&At, &Target, Some(&Tampered_Immutable)).is_err()
	);

	let mut Tampered_Paths = Expected.clone();

	Tampered_Paths.Cache_Policy.Immutable_Paths = vec!["/other/*".to_string()];

	assert!(Publish::Verify::Fn(&At, &Target, Some(&Tampered_Paths)).is_err());

	let mut Tampered_Host = Expected.clone();

	Tampered_Host.Base_URL = "https://example.invalid/".to_string();

	assert!(Publish::Verify::Fn(&At, &Target, Some(&Tampered_Host)).is_err());

	let mut Tampered_Files = Expected.clone();

	Tampered_Files.Files[0].SHA256 = "0".repeat(64);

	assert!(Publish::Verify::Fn(&At, &Target, Some(&Tampered_Files)).is_err());

	let mut Tampered_Directory = Expected.clone();

	Tampered_Directory.Directory = "Other/Rust/doc".to_string();

	assert!(
		Publish::Verify::Fn(&At, &Target, Some(&Tampered_Directory)).is_err()
	);

	let mut Tampered_Headers = Expected.clone();

	Tampered_Headers.Headers.push_str("\n");

	assert!(
		Publish::Verify::Fn(&At, &Target, Some(&Tampered_Headers)).is_err()
	);

	let mut Tampered_Key = Expected.clone();

	Tampered_Key.Cache_Key = "0".repeat(64);

	assert!(Publish::Verify::Fn(&At, &Target, Some(&Tampered_Key)).is_err());

	let mut Tampered_Links = Expected.clone();

	Tampered_Links.Links.push(Publish::Manifest::Link_Row {
		Name: "Other".to_string(),

		URL: "https://rust.documentation.other.editor.land/".to_string(),
	});

	assert!(Publish::Verify::Fn(&At, &Target, Some(&Tampered_Links)).is_err());

	let mut Tampered_Schema = Expected.clone();

	Tampered_Schema.Schema = "land.documentation.publish/0".to_string();

	assert!(Publish::Verify::Fn(&At, &Target, Some(&Tampered_Schema)).is_err());

	let mut Tampered_Tree = Expected.clone();

	Tampered_Tree.Tree = "Other".to_string();

	assert!(Publish::Verify::Fn(&At, &Target, Some(&Tampered_Tree)).is_err());

	let mut Tampered_Headers_Digest = Expected.clone();

	Tampered_Headers_Digest.Headers_Digest = "0".repeat(64);

	assert!(
		Publish::Verify::Fn(&At, &Target, Some(&Tampered_Headers_Digest))
			.is_err()
	);

	let mut Tampered_Files_Digest = Expected.clone();

	Tampered_Files_Digest.Files_Digest = "0".repeat(64);

	assert!(
		Publish::Verify::Fn(&At, &Target, Some(&Tampered_Files_Digest))
			.is_err()
	);

	let Headers_Path = Doc.join("_headers");

	fs::write(&Headers_Path, "/*\n  stale\n").expect("stale headers");

	assert!(Publish::Verify::Fn(&At, &Target, None).is_err());

	fs::remove_file(&Headers_Path).expect("remove headers");

	assert!(Publish::Verify::Fn(&At, &Target, None).is_err());

	Header::Fn(&At, &Target.Directory).expect("restore headers");

	Publish::Verify::Fn(&At, &Target, Some(&Expected))
		.expect("verify restored");

	fs::write(&Headers_Path, "/*\n  stale\n")
		.expect("stale headers for repair");

	let Repaired = Publish::Repair::Fn(
		&At,
		&Target,
		|Root: &Path,
		 Target: &Scope::Struct|
		 -> Type<Render::Outcome::Struct> {
			Header::Fn(Root, &Target.Directory).expect("repair headers");

			Ok(Render::Outcome::Struct {
				Name: Target.Name.clone(),

				Code: 0,

				Stdout: String::new(),

				Stderr: String::new(),

				Cache: Hosted::Stage::Cache_Status::Uncached,

				Why: Hosted::Stage::Why_Rebuilt::Always_Run,

				Input_Digest: String::new(),

				Output_Digest: None,

				Changed: false,
			})
		},
	)
	.expect("repair headers");

	assert!(Repaired.Repaired);

	assert!(Repaired.Recorded);

	assert!(Repaired.Success);

	let Expected =
		Publish::Cache::Expected(&At, "Water").expect("expected after repair");

	Publish::Verify::Fn(&At, &Target, Some(&Expected))
		.expect("verify repaired");

	{
		let Unrecorded = crate::Support::Land::Fn(
			"documentation-publish-header-policy-unrecorded",
		);

		let _Other = TestSupport::Environment::Cache::Fn(&Unrecorded, true);

		assert!(Publish::Cache::Expected(&Unrecorded, "Water").is_none());

		let _ = fs::remove_dir_all(&Unrecorded);
	}

	let Source = At.join("Element/Maintain/DocumentationCore/Source/_headers");

	fs::create_dir_all(Source.parent().expect("parent")).expect("policy dir");

	fs::write(&Source, Policy_Text.replace("\n", "\r\n"))
		.expect("crlf policy source");

	Header::Fn(&At, &Target.Directory).expect("write crlf headers");

	let CRLF_Manifest =
		Publish::Manifest::Fn(&At, &Target).expect("crlf manifest");

	assert_eq!(CRLF_Manifest.Cache_Policy, Parsed);

	Publish::Verify::Fn(&At, &Target, None).expect("verify crlf policy");

	fs::write(
		&Source,
		"/*\n  Access-Control-Allow-Origin: *\n  ! X-Frame-Options\n  Content-Security-Policy: frame-ancestors https://editor.land https://*.editor.land\n",
	)
	.expect("custom policy");

	Header::Fn(&At, &Target.Directory).expect("write custom headers");

	let Refused = Publish::Manifest::Fn(&At, &Target)
		.expect_err("custom policy without cache rules");

	assert!(Refused.contains("root Cache-Control"), "{Refused}");

	assert!(Publish::Verify::Fn(&At, &Target, None).is_err());

	fs::remove_file(&Source).expect("remove custom policy");

	Header::Fn(&At, &Target.Directory).expect("restore embedded headers");

	Publish::Verify::Fn(&At, &Target, None).expect("verify embedded");

	let _ = fs::remove_dir_all(&At);
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::Result::Type;
use ::DocumentationCore::{Header, Policy, Scope, Tree};
use LibraryMaintain::Documentation::{
	Publish::{Cache_Policy, Host},
	Render,
};
