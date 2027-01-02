//! # Contract::Tests::Support::Storage_Sample: the authoritative Common Rust DTO source text

/// Authoritative Common Rust DTO source text for the sample pins.
pub(crate) const Const: &str = "/// sample\n#[derive(Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Struct {\n\t/// key\n\tpub Key:String,\n\n\t#[serde(default, skip_serializing_if = \"Option::is_none\")]\n\tpub Value:Option<Value>,\n}\n";
