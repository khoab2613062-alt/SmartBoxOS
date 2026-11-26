//! BuildBox: local CLI for trusted source, invoked as an unprivileged Linux user over SSH.
//! No network listener, no disk formatting, no privileged mode.
use std::{env, fs, io, path::{Path, PathBuf}, process::{Command, ExitCode, Stdio}};
fn error(s: impl Into<String>) -> io::Error { io::Error::new(io::ErrorKind::Other, s.into()) }
fn mem_mib() -> io::Result<u64> {
    let s = fs::read_to_string("/proc/meminfo")?;
    s.lines().find_map(|l| l.strip_prefix("MemAvailable:").and_then(|v| v.split_whitespace().next()?.parse::<u64>().ok())).map(|v|v/1024).ok_or_else(||error("MemAvailable unavailable"))
}
fn choose_jobs(mem: u64, cpus: usize, max: usize) -> usize {
    // Leave at least 768 MiB headroom; approximately 1 GiB per compiler job.
    ((mem.saturating_sub(768)/1024) as usize).min(cpus).min(max).max(1)
}
fn uid() -> io::Result<u32> {
    let s = fs::read_to_string("/proc/self/status")?;
    s.lines().find_map(|l|l.strip_prefix("Uid:").and_then(|v|v.split_whitespace().nth(1)?.parse().ok())).ok_or_else(||error("effective UID unavailable"))
}
fn workspace() -> io::Result<PathBuf> {
    let home = env::var_os("HOME").ok_or_else(||error("HOME missing"))?;
    Ok(PathBuf::from(home).join("buildbox"))
}
fn init(root: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    if !root.exists() { fs::create_dir(root)?; }
    if fs::symlink_metadata(root)?.file_type().is_symlink() { return Err(error("workspace is a symlink")); }
    fs::set_permissions(root, fs::Permissions::from_mode(0o700))?;
    for name in ["projects", "cache"] {
        let p = root.join(name);
        if !p.exists() {fs::create_dir(&p)?;}
        if !fs::symlink_metadata(&p)?.is_dir() {return Err(error("workspace child is not a real directory"));}
    }
    Ok(())
}
fn project_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 80 && !s.starts_with('.') && s.bytes().all(|b|b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
fn project(root: &Path, name: &str) -> io::Result<PathBuf> {
    if !project_name(name) {return Err(error("project must be a simple name [A-Za-z0-9_-]"));}
    let base = fs::canonicalize(root.join("projects"))?;
    let p = base.join(name);
    if !fs::symlink_metadata(&p)?.is_dir() || fs::canonicalize(&p)? != p {return Err(error("project must be a real direct child directory"));}
    Ok(p)
}
fn storage(root: &Path) -> io::Result<()> {
    let status = Command::new("df").arg("-h").arg(root).status()?;
    if !status.success() {return Err(error("df failed"));} Ok(())
}
fn run(root: &Path, kind: &str, name: &str) -> io::Result<()> {
    let m = mem_mib()?;
    if m < 1792 {return Err(error("less than 1792 MiB available; stop other tasks first"));}
    let cpus = std::thread::available_parallelism().map(|n|n.get()).unwrap_or(1);
    let jobs = choose_jobs(m, cpus, 3);
    let p = project(root, name)?;
    // flock holds the advisory lock for the entire job. All jobs must use this CLI.
    let lock = root.join(".build.lock");
    let mut c = Command::new("flock");
    c.arg("-n").arg(&lock).current_dir(&p).stdin(Stdio::null());
    match kind {
        "cargo" => {
            if !p.join("Cargo.toml").is_file() || !p.join("Cargo.lock").is_file() {return Err(error("Cargo.toml and Cargo.lock required"));}
            c.arg("cargo").args(["build","--release","--locked","--jobs", &jobs.to_string()]);
            c.env("CARGO_BUILD_JOBS",jobs.to_string()).env("CARGO_INCREMENTAL","0");
            let cache = root.join("cache").join("sccache");
            if Command::new("sccache").arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().map(|s|s.success()).unwrap_or(false) {
                c.env("RUSTC_WRAPPER","sccache").env("SCCACHE_DIR",cache).env("SCCACHE_CACHE_SIZE","8G");
            }
        }
        "cmake" => {
            if !p.join("CMakeLists.txt").is_file(){return Err(error("CMakeLists.txt required"));}
            // The shell text is fixed, with jobs passed as a positional parameter.
            c.args(["sh","-c","cmake -S . -B .buildbox-cmake -DCMAKE_BUILD_TYPE=Release && cmake --build .buildbox-cmake --parallel \"$1\"","buildbox", &jobs.to_string()]);
        }
        _=>return Err(error("supported build types: cargo, cmake")),
    }
    println!("project={} type={kind} available_mib={m} jobs={jobs}",p.display());
    storage(root)?;
    let status=c.status()?;
    if !status.success(){return Err(error(format!("build failed or another build holds lock: {status}")));}
    println!("build complete; outputs under project target/release or .buildbox-cmake"); Ok(())
}
fn app() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.get(1).map(String::as_str)==Some("version") && args.len()==2 {println!("BuildBox {}",env!("CARGO_PKG_VERSION"));return Ok(());}
    if args.get(1).map(String::as_str)==Some("status") && args.len()==2 {
        let root=workspace()?;
        println!("arch={} available_mib={} workspace={}",env::consts::ARCH,mem_mib()?,root.display());
        if root.exists(){storage(&root)?;} return Ok(());
    }
    if uid()? == 0 {return Err(error("never run builds as root"));}
    let root=workspace()?;
    match args.get(1).map(String::as_str) {
        Some("init") if args.len()==2=>init(&root),
        Some("build") if args.len()==4=>{init(&root)?;run(&root,&args[2],&args[3])},
        _=>Err(error("usage: buildbox version | status | init | build <cargo|cmake> <project>")),
    }
}
fn main()->ExitCode {match app(){Ok(())=>ExitCode::SUCCESS,Err(e)=>{eprintln!("ERROR: {e}");ExitCode::FAILURE}}}
#[cfg(test)] mod tests {use super::*;#[test] fn jobs(){assert_eq!(choose_jobs(1792,8,3),1);assert_eq!(choose_jobs(5000,8,3),3);assert_eq!(choose_jobs(5000,2,3),2);}#[test] fn names(){assert!(project_name("ExamAI-1"));for s in ["../a",".foo","a/b","","a b"]{assert!(!project_name(s));}}}
