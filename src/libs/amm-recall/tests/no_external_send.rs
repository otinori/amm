//! Spec "要約は外部送信しない": guard rails that fail if someone adds a network
//! or process-spawning dependency/usage to this crate.
use std::path::Path;

#[test]
fn dependencies_are_limited_to_local_only_crates() {
  let toml = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
  let deps = toml.split("[dependencies]").nth(1).unwrap().split("[dev-dependencies]").next().unwrap();
  let names: Vec<&str> = deps.lines().filter_map(|l| l.split('=').next()).map(str::trim).filter(|n| !n.is_empty()).collect();
  for n in &names {
    assert!(["serde", "serde_json", "regex"].contains(n), "unexpected dependency `{n}`: amm-recall must stay free of network/process crates");
  }
}

#[test]
fn sources_do_not_use_network_or_process_apis() {
  let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
  for entry in std::fs::read_dir(src).unwrap() {
    let path = entry.unwrap().path();
    let text = std::fs::read_to_string(&path).unwrap();
    // only look at non-test code
    let code = text.split("#[cfg(test)]").next().unwrap();
    for banned in ["std::net", "std::process", "reqwest", "TcpStream", "Command::new", "hyper", "tokio::net"] {
      assert!(!code.contains(banned), "{} uses `{banned}`", path.display());
    }
  }
}
