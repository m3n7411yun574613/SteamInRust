//! The setup's file work: unpack the app, shortcuts, the "Apps & features"
//! entry, updating in place and uninstalling. Per-user only (no admin).

use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const APP_EXE: &str = "steam-rs.exe";
pub const UNINSTALL_EXE: &str = "uninstall.exe";
const UNINSTALL_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\SteamInRust";
const STEAM_LINK_KEY: &str = r"HKCU\Software\Classes\steam\shell\open\command";

/// The app files, zipped (see build.rs).
pub static PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.zip"));

pub fn has_payload() -> bool {
    PAYLOAD.len() > 22
}

#[derive(Default, Clone)]
pub struct Progress {
    pub fraction: f32,
    pub file: String,
    /// What happened so far, for "Show details" (like Steam's setup).
    pub log: Vec<String>,
    /// Bytes unpacked / total (the updater shows "x of y KB").
    pub bytes: (u64, u64),
    pub done: bool,
    pub error: Option<String>,
}

pub type Shared = Arc<Mutex<Progress>>;

#[derive(Clone)]
pub struct Options {
    pub dir: PathBuf,
    pub desktop: bool,
    pub start_menu: bool,
    /// Updating: keep shortcuts as they are.
    pub update: bool,
}

fn set(p: &Shared, f: impl FnOnce(&mut Progress)) {
    if let Ok(mut g) = p.lock() {
        f(&mut g);
    }
}

fn log(p: &Shared, line: String) {
    set(p, |g| g.log.push(line));
}

pub fn default_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    base.join("Programs").join("SteamInRust")
}

/// Where an earlier install lives, from its "Apps & features" entry.
pub fn installed_dir() -> Option<PathBuf> {
    let out = reg(&["query", UNINSTALL_KEY, "/v", "InstallLocation"])?;
    let line = out.lines().find(|l| l.contains("REG_SZ"))?;
    let path = PathBuf::from(line.split("REG_SZ").nth(1)?.trim());
    path.join(APP_EXE).exists().then_some(path)
}

/// Install or update. Waits up to `wait` for a running copy to close.
pub fn install(opts: &Options, p: &Shared, wait: Duration) -> Result<(), String> {
    std::fs::create_dir_all(&opts.dir).map_err(|e| format!("{}: {e}", opts.dir.display()))?;
    log(p, format!("Output folder: {}", opts.dir.display()));
    set(p, |g| g.file = i18n::tr_dyn("Waiting for SteamInRust to close…"));
    wait_unlocked(&opts.dir.join(APP_EXE), wait)?;

    let mut zip = zip::ZipArchive::new(Cursor::new(PAYLOAD)).map_err(|e| format!("payload: {e}"))?;
    let total: u64 = (0..zip.len()).filter_map(|i| zip.by_index(i).ok().map(|f| f.size())).sum::<u64>().max(1);
    let mut written = 0u64;
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = f.enclosed_name() else { continue };
        let out = opts.dir.join(&rel);
        if f.is_dir() {
            std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let name = rel.display().to_string();
        set(p, |g| g.file = format!("Extract: {name}"));
        let mut data = Vec::with_capacity(f.size() as usize);
        f.read_to_end(&mut data).map_err(|e| e.to_string())?;
        replace_file(&out, &data)?;
        written += data.len() as u64;
        log(p, format!("Extract: {}... 100%", rel.display()));
        set(p, |g| {
            g.fraction = 0.9 * written as f32 / total as f32;
            g.bytes = (written, total);
        });
    }

    // The uninstaller is this setup (it knows `--uninstall`).
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let un = opts.dir.join(UNINSTALL_EXE);
    if me != un {
        let bytes = std::fs::read(&me).map_err(|e| e.to_string())?;
        replace_file(&un, &bytes)?;
        log(p, format!("Created uninstaller: {}", un.display()));
    }
    set(p, |g| {
        g.fraction = 0.95;
        g.file = i18n::tr_dyn("Creating shortcuts…");
    });
    let exe = opts.dir.join(APP_EXE);
    if !opts.update {
        let _ = remove_shortcuts();
        if opts.start_menu {
            shortcut(&start_menu_link(), &exe)?;
            log(p, format!("Create shortcut: {}", start_menu_link().display()));
        }
        if opts.desktop {
            let link = desktop_dir()?.join("SteamInRust.lnk");
            shortcut(&link, &exe)?;
            log(p, format!("Create shortcut: {}", link.display()));
        }
    }
    register(&opts.dir)?;
    log(p, "Completed".into());
    set(p, |g| {
        g.fraction = 1.0;
        g.file = i18n::tr_dyn("Completed");
        g.done = true;
    });
    Ok(())
}

/// Remove the app. `data`: also delete settings, saved sign-ins and caches.
pub fn uninstall(dir: &Path, data: bool, p: &Shared) -> Result<(), String> {
    set(p, |g| g.file = i18n::tr_dyn("Waiting for SteamInRust to close…"));
    wait_unlocked(&dir.join(APP_EXE), Duration::from_secs(20))?;
    set(p, |g| {
        g.fraction = 0.2;
        g.file = i18n::tr_dyn("Removing shortcuts…");
    });
    remove_shortcuts()?;
    restore_steam_links(dir)?;
    delete_registry_key_if_present(UNINSTALL_KEY)?;
    delete_registry_value_if_present(
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
        "SteamInRust",
    )?;

    set(p, |g| {
        g.fraction = 0.4;
        g.file = i18n::tr_dyn("Removing files…");
    });
    let removed = remove_install_files(dir)?;
    log(p, format!("Removed {removed} installation entries"));

    if data {
        set(p, |g| {
            g.fraction = 0.7;
            g.file = i18n::tr_dyn("Removing your settings…");
        });
        for path in data_dirs() {
            if remove_directory_if_exists(&path)? {
                log(p, format!("Removed user data: {}", path.display()));
            }
        }
    }

    // The uninstaller cannot delete its own file while running. The helper
    // waits for this process to exit and records a diagnostic if cleanup fails.
    schedule_delete(dir)?;
    log(p, "Final installer-folder cleanup scheduled".into());
    set(p, |g| {
        g.fraction = 1.0;
        g.file = i18n::tr_dyn("Completed");
        g.done = true;
    });
    Ok(())
}

/// Remove install contents but preserve the currently running uninstaller.
/// file_type() deliberately avoids following directory symlinks.
fn remove_install_files(dir: &Path) -> Result<usize, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut removed = 0usize;
    for entry in entries {
        let entry = entry.map_err(|e| format!("could not enumerate {}: {e}", dir.display()))?;
        if entry.file_name() == UNINSTALL_EXE {
            continue;
        }
        let path = entry.path();
        let kind = entry.file_type().map_err(|e| format!("{}: {e}", path.display()))?;
        let result = if kind.is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
        match result {
            Ok(()) => removed += 1,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("could not remove {}: {error}", path.display())),
        }
    }
    Ok(removed)
}

/// Remove a user-data directory, treating an already absent path as success.
fn remove_directory_if_exists(path: &Path) -> Result<bool, String> {
    match std::fs::remove_dir_all(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("could not remove user data {}: {error}", path.display())),
    }
}

/// Remove a shortcut without hiding permission or I/O errors.
fn remove_file_if_exists(path: &Path) -> Result<(), String> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("could not remove {}: {error}", path.display())),
    }
}

fn registry_error(output: &std::process::Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if stderr.is_empty() {
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    } else {
        stderr
    }
}

fn is_registry_missing(message: &str) -> bool {
    let message = message.to_ascii_lowercase();
    message.contains("unable to find") || message.contains("cannot find") || message.contains("not found")
}

fn registry_query_exists(args: &[&str]) -> Result<bool, String> {
    let output = reg_output(args)?;
    if output.status.success() {
        Ok(true)
    } else {
        let detail = registry_error(&output);
        if is_registry_missing(&detail) {
            Ok(false)
        } else {
            Err(format!("reg {} failed: {detail}", args.join(" ")))
        }
    }
}

fn delete_registry_key_if_present(key: &str) -> Result<(), String> {
    if registry_query_exists(&["query", key])? {
        reg_checked(&["delete", key, "/f"])?;
    }
    Ok(())
}

fn delete_registry_value_if_present(key: &str, value: &str) -> Result<(), String> {
    if registry_query_exists(&["query", key, "/v", value])? {
        reg_checked(&["delete", key, "/v", value, "/f"])?;
    }
    Ok(())
}

/// Settings, sign-ins and caches the app keeps outside its folder.
fn data_dirs() -> Vec<PathBuf> {
    // %APPDATA%\SteamInRust and %LOCALAPPDATA%\SteamInRust (the program
    // itself is in %LOCALAPPDATA%\Programs, a different folder).
    ["APPDATA", "LOCALAPPDATA"].iter().filter_map(|v| std::env::var_os(v)).map(|b| PathBuf::from(b).join("SteamInRust")).collect()
}

/// Write `data` to `path`, also when an old copy is in the way.
fn replace_file(path: &Path, data: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension("new");
    {
        let mut f = std::fs::File::create(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
        f.write_all(data).map_err(|e| format!("{}: {e}", tmp.display()))?;
        f.sync_all().map_err(|e| format!("{}: {e}", tmp.display()))?;
    }

    if !path.exists() {
        return std::fs::rename(&tmp, path).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("{}: {e}", path.display())
        });
    }

    // Never delete the working copy to make room for an update. Keep it as a
    // rollback file until the new file is in place; if replacement fails,
    // restore the previous version instead of leaving the install broken.
    let old = path.with_extension("old");
    if old.exists() {
        std::fs::remove_file(&old).map_err(|e| format!("{}: {e}", old.display()))?;
    }
    std::fs::rename(path, &old).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("{}: {e}", path.display())
    })?;

    match std::fs::rename(&tmp, path) {
        Ok(()) => {
            let _ = std::fs::remove_file(&old);
            Ok(())
        }
        Err(error) => {
            let restore = std::fs::rename(&old, path);
            let _ = std::fs::remove_file(&tmp);
            match restore {
                Ok(()) => Err(format!("{}: {error}; previous file restored", path.display())),
                Err(restore_error) => Err(format!(
                    "{}: replacement failed ({error}) and rollback failed ({restore_error}); previous file remains at {}",
                    path.display(),
                    old.display()
                )),
            }
        }
    }
}

/// Wait until `exe` isn't running (it can be renamed again).
fn wait_unlocked(exe: &Path, wait: Duration) -> Result<(), String> {
    if !exe.exists() {
        return Ok(());
    }
    let probe = exe.with_extension("probe");
    let start = Instant::now();
    loop {
        if std::fs::rename(exe, &probe).is_ok() {
            let _ = std::fs::rename(&probe, exe);
            return Ok(());
        }
        if start.elapsed() > wait {
            return Err(i18n::tr_dyn("SteamInRust is still running. Close it (also from the tray) and try again."));
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}

fn register(dir: &Path) -> Result<(), String> {
    let exe = dir.join(APP_EXE).display().to_string();
    let un = dir.join(UNINSTALL_EXE).display().to_string();
    let size_kb: u64 = std::fs::read_dir(dir).map(|r| r.flatten().filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum::<u64>() / 1024).unwrap_or(0);
    let values: [(&str, &str, String); 10] = [
        ("DisplayName", "REG_SZ", "SteamInRust".into()),
        ("DisplayVersion", "REG_SZ", env!("CARGO_PKG_VERSION").into()),
        ("Publisher", "REG_SZ", "SteamInRust".into()),
        ("DisplayIcon", "REG_SZ", format!("{exe},0")),
        ("InstallLocation", "REG_SZ", dir.display().to_string()),
        ("UninstallString", "REG_SZ", format!("\"{un}\" --uninstall")),
        ("QuietUninstallString", "REG_SZ", format!("\"{un}\" --uninstall --quiet")),
        ("EstimatedSize", "REG_DWORD", size_kb.to_string()),
        ("NoModify", "REG_DWORD", "1".into()),
        ("NoRepair", "REG_DWORD", "1".into()),
    ];
    for (name, kind, value) in values {
        reg(&["add", UNINSTALL_KEY, "/v", name, "/t", kind, "/d", &value, "/f"]).ok_or_else(|| i18n::tr_dyn("Windows refused the change"))?;
    }
    Ok(())
}

/// If the app took over `steam://` links, give them back.
fn restore_steam_links(dir: &Path) -> Result<(), String> {
    let output = reg_output(&["query", STEAM_LINK_KEY, "/ve"])?;
    if !output.status.success() {
        let detail = registry_error(&output);
        if is_registry_missing(&detail) {
            return Ok(());
        }
        return Err(format!("could not inspect the current steam:// handler: {detail}"));
    }
    let current = String::from_utf8_lossy(&output.stdout);
    let ours = current.to_lowercase().contains(&dir.display().to_string().to_lowercase());
    if !ours {
        return Ok(());
    }
    let backup_path = directories::ProjectDirs::from("dev", "SteamInRust", "SteamInRust")
        .map(|d| d.config_dir().join("steam-protocol-backup.txt"));
    let backup = match backup_path {
        Some(path) => match std::fs::read_to_string(&path) {
            Ok(value) => Some(value),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(format!("could not read previous steam:// handler backup {}: {error}", path.display())),
        },
        None => None,
    };
    match backup.filter(|b| !b.trim().is_empty()) {
        Some(old) => {
            reg_checked(&["add", STEAM_LINK_KEY, "/ve", "/d", old.trim(), "/f"])
                .map_err(|e| format!("could not restore the previous steam:// handler: {e}"))?;
        }
        None => {
            reg_checked(&["delete", r"HKCU\Software\Classes\steam", "/f"])
                .map_err(|e| format!("could not remove the BLACKSITE steam:// handler: {e}"))?;
        }
    }
    Ok(())
}

fn start_menu_link() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default();
    base.join(r"Microsoft\Windows\Start Menu\Programs\SteamInRust.lnk")
}

fn desktop_dir() -> Result<PathBuf, String> {
    let out = powershell("[Environment]::GetFolderPath('Desktop')")?;
    Ok(PathBuf::from(out.trim()))
}

fn remove_shortcuts() -> Result<(), String> {
    remove_file_if_exists(&start_menu_link())?;
    remove_file_if_exists(&desktop_dir()?.join("SteamInRust.lnk"))?;
    Ok(())
}

fn shortcut(link: &Path, target: &Path) -> Result<(), String> {
    let q = |p: &Path| p.display().to_string().replace('\'', "''");
    let dir = target.parent().unwrap_or(target);
    let script = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}');$s.TargetPath='{}';$s.WorkingDirectory='{}';$s.IconLocation='{},0';$s.Description='SteamInRust';$s.Save()",
        q(link),
        q(target),
        q(dir),
        q(target)
    );
    powershell(&script).map(|_| ())
}

fn schedule_delete(dir: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Wait for this uninstaller to exit, retry removal, and leave a
        // diagnostic in %TEMP% rather than silently pretending cleanup worked.
        let script = format!(
            "Wait-Process -Id {pid} -ErrorAction SilentlyContinue; $lastError = ''; for ($i = 0; $i -lt 20; $i++) {{ Start-Sleep -Milliseconds 500; try {{ Remove-Item -LiteralPath '{dir}' -Recurse -Force -ErrorAction Stop }} catch {{ $lastError = $_.Exception.Message }}; if (-not (Test-Path -LiteralPath '{dir}')) {{ break }} }}; if (Test-Path -LiteralPath '{dir}') {{ $log = Join-Path $env:TEMP 'BLACKSITE-Uninstall.log'; Set-Content -LiteralPath $log -Value ('BLACKSITE could not remove the final install folder: {dir}. ' + $lastError) -Encoding UTF8 }}",
            pid = std::process::id(),
            dir = dir.display().to_string().replace('\'', "''")
        );
        std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
            .creation_flags(0x0800_0000 | 0x0000_0008)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("could not schedule removal of {}: {e}", dir.display()))?;
    }
    #[cfg(not(windows))]
    let _ = dir;
    Ok(())
}

/// The language picked in setup becomes the app's language on its first
/// start (the app reads this file only while it has no saved choice).
pub fn save_language(code: &str) {
    if let Some(d) = directories::ProjectDirs::from("dev", "SteamInRust", "SteamInRust") {
        let _ = std::fs::create_dir_all(d.config_dir());
        let _ = std::fs::write(d.config_dir().join("language"), code);
    }
}

/// Bytes the app needs (for "Space required").
pub fn payload_size() -> u64 {
    zip::ZipArchive::new(Cursor::new(PAYLOAD)).map(|mut z| (0..z.len()).filter_map(|i| z.by_index(i).ok().map(|f| f.size())).sum()).unwrap_or(0)
}

/// Free space on the drive of `dir` (for "Space available").
pub fn free_space(dir: &Path) -> Option<u64> {
    let drive = dir.components().next()?.as_os_str().to_string_lossy().trim_end_matches(':').to_string();
    let out = powershell(&format!("(Get-PSDrive -Name '{}').Free", drive.replace('\'', ""))).ok()?;
    out.trim().parse().ok()
}

/// Start the installed app.
pub fn launch(dir: &Path) {
    let _ = std::process::Command::new(dir.join(APP_EXE)).current_dir(dir).spawn();
}

fn hidden(cmd: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

fn reg_output(args: &[&str]) -> Result<std::process::Output, String> {
    hidden(std::process::Command::new("reg").args(args))
        .output()
        .map_err(|e| format!("could not run reg.exe: {e}"))
}

fn reg(args: &[&str]) -> Option<String> {
    let out = reg_output(args).ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn reg_checked(args: &[&str]) -> Result<(), String> {
    let out = reg_output(args)?;
    if out.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let detail = if stderr.is_empty() { stdout } else { stderr };
        Err(format!("reg {} failed: {detail}", args.join(" ")))
    }
}

fn powershell(script: &str) -> Result<String, String> {
    // UTF-8 output: paths like a OneDrive "Рабочий стол" desktop came back
    // garbled in the console's code page.
    let script = format!("[Console]::OutputEncoding = [Text.Encoding]::UTF8; {script}");
    let out = hidden(std::process::Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &script])).output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn test_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("blacksite-installer-{name}-{}", std::process::id()))
    }

    #[test]
    fn replace_file_creates_and_replaces_without_losing_content() {
        let dir = test_path("replace");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("app.bin");

        replace_file(&file, b"old version").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"old version");

        replace_file(&file, b"new version").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"new version");
        assert!(!file.with_extension("old").exists());
        assert!(!file.with_extension("new").exists());

        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn remove_install_files_keeps_uninstaller_and_removes_nested_payload() {
        let dir = test_path("remove-install-files");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("nested")).unwrap();
        std::fs::write(dir.join(APP_EXE), b"app").unwrap();
        std::fs::write(dir.join(UNINSTALL_EXE), b"uninstaller").unwrap();
        std::fs::write(dir.join("nested").join("payload.bin"), b"payload").unwrap();

        assert_eq!(remove_install_files(&dir).unwrap(), 2);
        assert!(dir.join(UNINSTALL_EXE).is_file());
        assert!(!dir.join(APP_EXE).exists());
        assert!(!dir.join("nested").exists());

        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn remove_directory_if_exists_is_idempotent() {
        let dir = test_path("remove-user-data");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        assert!(remove_directory_if_exists(&dir).unwrap());
        assert!(!remove_directory_if_exists(&dir).unwrap());
    }

    #[test]
    fn registry_missing_detection_does_not_hide_access_errors() {
        assert!(is_registry_missing("ERROR: The system was unable to find the specified registry key or value."));
        assert!(is_registry_missing("The system cannot find the file specified."));
        assert!(!is_registry_missing("ERROR: Access is denied."));
    }

}
