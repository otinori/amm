#[cfg(unix)]
fn main() {
  use amm_launch::{client, daemon, proto::*, watchdog};
  use std::path::PathBuf;

  let args: Vec<String> = std::env::args().skip(1).collect();
  let usage = "usage: amm-launch <run <profile> [--cwd DIR] | ls | stop <id> | attach <id> | trust <profiles.amm> | daemon | shutdown> [--profiles FILE]";

  // global option: --profiles FILE (default: env AMM_PROFILES, else exe-adjacent, else ~/Documents)
  let mut rest: Vec<String> = vec![];
  let mut profiles: Option<String> = None;
  let mut cwd: Option<String> = None;
  let mut it = args.into_iter();
  while let Some(a) = it.next() {
    match a.as_str() {
      "--profiles" => profiles = it.next(),
      "--cwd" => cwd = it.next(),
      _ => rest.push(a),
    }
  }
  let profiles_path = || -> String {
    if let Some(p) = &profiles {
      return p.clone();
    }
    if let Ok(p) = std::env::var("AMM_PROFILES") {
      return p;
    }
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())) {
      let p = dir.join("profiles.amm");
      if p.is_file() {
        return p.to_string_lossy().into_owned();
      }
    }
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home).join("Documents").join("profiles.amm").to_string_lossy().into_owned()
  };
  let fail = |m: String| -> ! {
    eprintln!("error: {m}");
    std::process::exit(1)
  };

  match rest.first().map(String::as_str) {
    Some("__watchdog") => watchdog::run_watchdog(),
    Some("daemon") => {
      if let Err(e) = daemon::run_daemon(amm_profile::trusted_paths_file()) {
        fail(e)
      }
    }
    Some("run") => {
      let Some(name) = rest.get(1) else { fail(usage.into()) };
      let abs = std::fs::canonicalize(profiles_path()).unwrap_or_else(|e| fail(format!("profiles file: {e}")));
      match client::request(&Request::Run { profile: name.clone(), profiles_path: abs.to_string_lossy().into_owned(), cwd }, true) {
        Ok(r) if r.ok => println!("started id={}", r.id.unwrap_or(0)),
        Ok(r) => fail(r.error.unwrap_or_default()),
        Err(e) => fail(e),
      }
    }
    Some("ls") => match client::request(&Request::Ls, false) {
      Ok(r) => {
        for i in r.items {
          println!("{}\t{}\tpid={}\t{}", i.id, i.profile, i.pid, if i.alive { "running" } else { "exited" });
        }
      }
      Err(e) => fail(e),
    },
    Some("stop") => {
      let id: u32 = rest.get(1).and_then(|s| s.parse().ok()).unwrap_or_else(|| fail(usage.into()));
      match client::request(&Request::Stop { id }, false) {
        Ok(r) if r.ok => println!("stopping {id}"),
        Ok(r) => fail(r.error.unwrap_or_default()),
        Err(e) => fail(e),
      }
    }
    Some("attach") => {
      let id: u32 = rest.get(1).and_then(|s| s.parse().ok()).unwrap_or_else(|| fail(usage.into()));
      if let Err(e) = client::attach(id) {
        fail(e)
      }
    }
    Some("shutdown") => match client::request(&Request::Shutdown, false) {
      Ok(_) => println!("daemon shutting down"),
      Err(e) => fail(e),
    },
    Some("trust") => {
      // review S1: show what would be executed, require explicit confirmation.
      let Some(p) = rest.get(1) else { fail(usage.into()) };
      let path = std::fs::canonicalize(p).unwrap_or_else(|e| fail(format!("{p}: {e}")));
      let ps = amm_profile::load_profiles(&path).unwrap_or_else(|e| fail(e));
      println!("{} defines these commands:", path.display());
      for x in &ps {
        println!("  {:<20} {} {}", x.name, x.executable, x.args.join(" "));
      }
      print!("Trust this file (and re-confirm if it changes)? [y/N] ");
      use std::io::Write;
      let _ = std::io::stdout().flush();
      let mut ans = String::new();
      let _ = std::io::stdin().read_line(&mut ans);
      if ans.trim().eq_ignore_ascii_case("y") {
        amm_profile::mark_trusted(&path).unwrap_or_else(|e| fail(e.to_string()));
        println!("trusted");
      } else {
        println!("not trusted");
        std::process::exit(2);
      }
    }
    _ => fail(usage.into()),
  }
}

#[cfg(not(unix))]
fn main() {
  eprintln!("amm-launch: Windows is not implemented yet (needs Job Object + Named Pipe support)");
  std::process::exit(1);
}
