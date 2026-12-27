//! Native side of the notes app: the few things a web page can't do on its own —
//! read and write your files, run git, move files to the Recycle Bin, pick a folder.
//! The page calls these through `window.__TAURI__.core.invoke(...)`.

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde::Serialize;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, UNIX_EPOCH};
use wait_timeout::ChildExt;

fn home() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// `~/x` and `~` point at the home folder, everything else is used as given.
fn expand(p: &str) -> PathBuf {
    if p == "~" {
        home()
    } else if let Some(rest) = p.strip_prefix("~/").or_else(|| p.strip_prefix("~\\")) {
        home().join(rest)
    } else {
        PathBuf::from(p)
    }
}

fn err<E: std::fmt::Display>(e: E) -> String {
    // keep the errno-style prefix the page already understands
    let s = e.to_string();
    if s.contains("cannot find") || s.contains("No such file") || s.contains("not found") {
        format!("ENOENT: {s}")
    } else if s.contains("denied") {
        format!("EPERM: {s}")
    } else {
        s
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    name: String,
    is_file: bool,
    is_directory: bool,
    is_symbolic_link: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Stat {
    size: u64,
    mtime_ms: f64,
    is_file: bool,
    is_directory: bool,
    is_symbolic_link: bool,
}

#[derive(Serialize)]
struct ExecOut {
    stdout: String,
    stderr: String,
    code: Option<i32>,
    signal: Option<String>,
}

#[tauri::command]
fn fs_read(path: String, encoding: Option<String>) -> Result<String, String> {
    let bytes = std::fs::read(expand(&path)).map_err(err)?;
    Ok(match encoding.as_deref() {
        Some("base64") => B64.encode(bytes),
        _ => String::from_utf8_lossy(&bytes).into_owned(),
    })
}

#[tauri::command]
fn fs_write(path: String, data: String, encoding: Option<String>) -> Result<(), String> {
    let p = expand(&path);
    let bytes = match encoding.as_deref() {
        Some("base64") => B64.decode(data).map_err(err)?,
        _ => data.into_bytes(),
    };
    std::fs::write(p, bytes).map_err(err)
}

#[tauri::command]
fn fs_readdir(path: String) -> Result<Vec<Entry>, String> {
    let mut out = vec![];
    for e in std::fs::read_dir(expand(&path)).map_err(err)? {
        let e = e.map_err(err)?;
        let ft = e.file_type().map_err(err)?;
        // follow links so a linked folder still opens like a folder
        let meta = std::fs::metadata(e.path()).ok();
        out.push(Entry {
            name: e.file_name().to_string_lossy().into_owned(),
            is_file: meta.as_ref().map(|m| m.is_file()).unwrap_or(ft.is_file()),
            is_directory: meta.as_ref().map(|m| m.is_dir()).unwrap_or(ft.is_dir()),
            is_symbolic_link: ft.is_symlink(),
        });
    }
    Ok(out)
}

fn stat_of(p: &Path, follow: bool) -> Result<Stat, String> {
    let m = if follow { std::fs::metadata(p) } else { std::fs::symlink_metadata(p) }.map_err(err)?;
    let mtime = m
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs_f64() * 1000.0)
        .unwrap_or(0.0);
    Ok(Stat {
        size: m.len(),
        mtime_ms: mtime,
        is_file: m.is_file(),
        is_directory: m.is_dir(),
        is_symbolic_link: m.file_type().is_symlink(),
    })
}

#[tauri::command]
fn fs_stat(path: String) -> Result<Stat, String> {
    stat_of(&expand(&path), true)
}

#[tauri::command]
fn fs_exists(path: String) -> bool {
    expand(&path).exists()
}

#[tauri::command]
fn fs_mkdir(path: String) -> Result<(), String> {
    std::fs::create_dir_all(expand(&path)).map_err(err)
}

#[tauri::command]
fn fs_rename(from: String, to: String) -> Result<(), String> {
    std::fs::rename(expand(&from), expand(&to)).map_err(err)
}

#[tauri::command]
fn fs_realpath(path: String) -> Result<String, String> {
    // dunce avoids Windows' \\?\C:\ form
    let p = dunce::canonicalize(expand(&path)).map_err(err)?;
    Ok(p.to_string_lossy().into_owned())
}

#[tauri::command]
fn trash_item(path: String) -> Result<(), String> {
    trash::delete(expand(&path)).map_err(err)
}

#[tauri::command]
fn show_in_folder(path: String) -> Result<(), String> {
    let p = expand(&path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        Command::new("explorer")
            .raw_arg(format!("/select,\"{}\"", p.display()))
            .spawn()
            .map_err(err)?;
    }
    #[cfg(target_os = "macos")]
    Command::new("open").arg("-R").arg(&p).spawn().map_err(err)?;
    #[cfg(all(unix, not(target_os = "macos")))]
    Command::new("xdg-open").arg(p.parent().unwrap_or(&p)).spawn().map_err(err)?;
    Ok(())
}

#[tauri::command]
fn open_external(url: String) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("only web links can be opened".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        Command::new("cmd")
            .raw_arg(format!("/C start \"\" \"{}\"", url.replace('"', "")))
            .creation_flags(0x0800_0000)
            .spawn()
            .map_err(err)?;
    }
    #[cfg(target_os = "macos")]
    Command::new("open").arg(&url).spawn().map_err(err)?;
    #[cfg(all(unix, not(target_os = "macos")))]
    Command::new("xdg-open").arg(&url).spawn().map_err(err)?;
    Ok(())
}

/// Run a shell command (used for git). Windows: cmd.exe, elsewhere: sh.
/// Runs on a worker thread so the window stays responsive during long uploads.
#[tauri::command]
async fn exec(command: String, cwd: Option<String>, timeout: Option<u64>) -> Result<ExecOut, String> {
    tauri::async_runtime::spawn_blocking(move || run_cmd(command, cwd, timeout))
        .await
        .map_err(err)?
}

fn run_cmd(command: String, cwd: Option<String>, timeout: Option<u64>) -> Result<ExecOut, String> {
    #[cfg(windows)]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new("cmd");
        // /S + outer quotes: cmd keeps the inner command exactly as written
        c.raw_arg(format!("/D /S /C \"{}\"", command));
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: no console flashing up
        c
    };
    #[cfg(not(windows))]
    let mut cmd = {
        let mut c = Command::new("sh");
        c.arg("-c").arg(&command);
        // apps started from Finder get a bare PATH: add the usual places git / gh live (Homebrew, Xcode tools)
        let path = std::env::var("PATH").unwrap_or_default();
        c.env("PATH", format!("/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin:{}", path));
        c
    };
    if let Some(d) = cwd {
        cmd.current_dir(expand(&d));
    }
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(err)?;
    let mut so = child.stdout.take().unwrap();
    let mut se = child.stderr.take().unwrap();
    // drain both pipes in the background so a chatty command can't block
    let t1 = std::thread::spawn(move || {
        let mut b = vec![];
        let _ = so.read_to_end(&mut b);
        b
    });
    let t2 = std::thread::spawn(move || {
        let mut b = vec![];
        let _ = se.read_to_end(&mut b);
        b
    });
    let limit = Duration::from_millis(timeout.unwrap_or(120_000));
    let (code, signal) = match child.wait_timeout(limit).map_err(err)? {
        Some(status) => (status.code(), None),
        None => {
            let _ = child.kill();
            let _ = child.wait();
            (None, Some("SIGTERM".to_string()))
        }
    };
    let stdout = String::from_utf8_lossy(&t1.join().unwrap_or_default()).into_owned();
    let stderr = String::from_utf8_lossy(&t2.join().unwrap_or_default()).into_owned();
    Ok(ExecOut { stdout, stderr, code, signal })
}

#[tauri::command]
async fn pick_folder(start: Option<String>) -> Option<String> {
    let mut d = rfd::AsyncFileDialog::new().set_title("Open a notes folder");
    if let Some(s) = start {
        let p = expand(&s);
        if p.is_dir() {
            d = d.set_directory(p);
        }
    }
    d.pick_folder().await.map(|f| f.path().to_string_lossy().into_owned())
}

#[tauri::command]
fn platform() -> &'static str {
    if cfg!(windows) {
        "win32"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    }
}

#[tauri::command]
fn home_dir() -> String {
    home().to_string_lossy().into_owned()
}

pub fn run_app() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            fs_read, fs_write, fs_readdir, fs_stat, fs_exists, fs_mkdir, fs_rename, fs_realpath,
            trash_item, show_in_folder, open_external, exec, pick_folder, platform, home_dir
        ])
        .run(tauri::generate_context!())
        .expect("error while running the notes app");
}

pub fn run() {
    run_app()
}
