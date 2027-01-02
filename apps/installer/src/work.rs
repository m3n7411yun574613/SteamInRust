//! The setup's file work: unpack the app, shortcuts, the "Apps & features"
//! entry, updating in place and uninstalling. Per-user only (no admin).

use std::io::{Cursor, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const APP_EXE: &str = "steam-rs.exe";
pub const UNINSTALL_EXE: &str = "uninstall.exe";
const UNINSTALL_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\SteamInRust";
const STEAM_LINK_KEY: &str = r"HKCU\Software\Classes\steam\shell\open\command";

/// Win32 ERROR_FILE_NOT_FOUND and ERROR_PATH_NOT_FOUND. Keep this numeric
/// mapping platform-neutral so the idempotency rule can be unit-tested.
fn is_missing_registry_code(code: i32) -> bool {
    matches!(code, 2 | 3)
}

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
        let out = safe_install_path(&opts.dir, &rel)?;
        if f.is_dir() {
            std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            safe_install_path(&opts.dir, &rel)?;
            continue;
        }
        if let Some(parent) = rel.parent() {
            let parent_out = safe_install_path(&opts.dir, parent)?;
            std::fs::create_dir_all(&parent_out).map_err(|e| e.to_string())?;
        }
        safe_install_path(&opts.dir, &rel)?;
        let name = rel.display().to_string();
        set(p, |g| g.file = format!("Extract: {name}"));
        let mut data = Vec::with_capacity(f.size() as usize);
        f.read_to_end(&mut data).map_err(|e| e.to_string())?;
        replace_file(&opts.dir, &rel, &data)?;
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
        replace_file(&opts.dir, Path::new(UNINSTALL_EXE), &bytes)?;
        log(p, format!("Created uninstaller: {}", un.display()));
    }
    set(p, |g| {
        g.fraction = 0.95;
        g.file = i18n::tr_dyn("Creating shortcuts…");
    });
    let exe = opts.dir.join(APP_EXE);
    if !opts.update {
        remove_shortcuts()?;
        if opts.start_menu {
            let link = start_menu_link()?;
            shortcut(&link, &exe)?;
            log(p, format!("Create shortcut: {}", link.display()));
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

    // Remove the Add/Remove Programs entry last, so a failed file or data
    // cleanup can be retried from the still-registered uninstaller.
    delete_registry_key_if_present(UNINSTALL_KEY)?;
    delete_registry_value_if_present(
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
        "SteamInRust",
    )?;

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

#[cfg(windows)]
mod registry {
    use std::ffi::c_void;

    #[allow(non_snake_case)]
    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegGetValueW(
            key: isize,
            sub_key: *const u16,
            value_name: *const u16,
            flags: u32,
            value_type: *mut u32,
            data: *mut c_void,
            data_size: *mut u32,
        ) -> i32;
        fn RegSetKeyValueW(
            key: isize,
            sub_key: *const u16,
            value_name: *const u16,
            kind: u32,
            data: *const c_void,
            data_size: u32,
        ) -> i32;
        fn RegDeleteTreeW(key: isize, sub_key: *const u16) -> i32;
        fn RegDeleteKeyW(key: isize, sub_key: *const u16) -> i32;
        fn RegDeleteKeyValueW(key: isize, sub_key: *const u16, value_name: *const u16) -> i32;
    }

    const HKEY_CURRENT_USER: isize = 0x8000_0001u32 as i32 as isize;
    const RRF_RT_REG_SZ: u32 = 0x0000_0002;
    const REG_SZ: u32 = 1;

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn relative_key(key: &str) -> Result<Vec<u16>, String> {
        let path = key.strip_prefix("HKCU\\")
            .ok_or_else(|| format!("unsupported registry root in {key}"))?;
        Ok(wide(path))
    }

    fn check(operation: &str, code: i32) -> Result<(), String> {
        if code == 0 {
            Ok(())
        } else {
            Err(format!("{operation} failed with Windows registry error {code}"))
        }
    }

    pub fn read_string(key: &str, name: &str) -> Result<Option<String>, String> {
        let (key, name) = (relative_key(key)?, wide(name));
        let mut size = 0u32;
        let code = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut size,
            )
        };
        if super::is_missing_registry_code(code) {
            return Ok(None);
        }
        check("read registry value size", code)?;
        if size == 0 {
            return Ok(Some(String::new()));
        }

        let mut buffer = vec![0u16; (size as usize + 1) / 2];
        let mut actual_size = size;
        let code = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buffer.as_mut_ptr().cast(),
                &mut actual_size,
            )
        };
        check("read registry value", code)?;
        let end = buffer.iter().position(|unit| *unit == 0).unwrap_or(buffer.len());
        Ok(Some(String::from_utf16_lossy(&buffer[..end])))
    }

    pub fn set_string(key: &str, name: &str, value: &str) -> Result<(), String> {
        let (key, name, value) = (relative_key(key)?, wide(name), wide(value));
        let size = (value.len() * std::mem::size_of::<u16>()) as u32;
        let code = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                value.as_ptr().cast(),
                size,
            )
        };
        check("restore registry string", code)
    }

    pub fn delete_tree(key: &str) -> Result<(), String> {
        let key = relative_key(key)?;
        let code = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, key.as_ptr()) };
        if super::is_missing_registry_code(code) {
            return Ok(());
        }
        check("delete registry tree contents", code)?;

        // RegDeleteTreeW clears values and descendants but leaves the named
        // root key itself, so remove that empty key in a second operation.
        let code = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, key.as_ptr()) };
        if super::is_missing_registry_code(code) {
            Ok(())
        } else {
            check("delete registry key", code)
        }
    }

    pub fn delete_value(key: &str, name: &str) -> Result<(), String> {
        let (key, name) = (relative_key(key)?, wide(name));
        let code = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) };
        if super::is_missing_registry_code(code) {
            Ok(())
        } else {
            check("delete registry value", code)
        }
    }
}

#[cfg(not(windows))]
mod registry {
    pub fn read_string(_key: &str, _name: &str) -> Result<Option<String>, String> {
        Ok(None)
    }
    pub fn set_string(_key: &str, _name: &str, _value: &str) -> Result<(), String> {
        Ok(())
    }
    pub fn delete_tree(_key: &str) -> Result<(), String> {
        Ok(())
    }
    pub fn delete_value(_key: &str, _name: &str) -> Result<(), String> {
        Ok(())
    }
}

fn delete_registry_key_if_present(key: &str) -> Result<(), String> {
    registry::delete_tree(key)
}

fn delete_registry_value_if_present(key: &str, value: &str) -> Result<(), String> {
    registry::delete_value(key, value)
}

/// Settings, sign-ins and caches the app keeps outside its folder.
fn data_dirs() -> Vec<PathBuf> {
    // %APPDATA%\SteamInRust and %LOCALAPPDATA%\SteamInRust (the program
    // itself is in %LOCALAPPDATA%\Programs, a different folder).
    ["APPDATA", "LOCALAPPDATA"].iter().filter_map(|v| std::env::var_os(v)).map(|b| PathBuf::from(b).join("SteamInRust")).collect()
}

/// Return true for a symlink on Unix and any reparse point on Windows.
fn is_reparse_point(metadata: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

/// Resolve a payload-relative path without traversing an existing symlink or
/// Windows reparse point below the selected installation directory.
///
/// The root itself is canonicalized deliberately: a user may choose an
/// installation directory that is itself a junction, but payload entries
/// must not redirect individual writes somewhere else.
fn safe_install_path(root: &Path, relative: &Path) -> Result<PathBuf, String> {
    let root = root
        .canonicalize()
        .map_err(|error| format!("could not resolve install directory {}: {error}", root.display()))?;
    let components: Vec<_> = relative.components().collect();
    let mut candidate = root;

    for (index, component) in components.iter().enumerate() {
        let Component::Normal(name) = component else {
            return Err(format!("unsafe relative install path: {}", relative.display()));
        };
        candidate.push(name);

        match std::fs::symlink_metadata(&candidate) {
            Ok(metadata) => {
                if is_reparse_point(&metadata) {
                    return Err(format!(
                        "refusing to write through a symlink or reparse point: {}",
                        candidate.display()
                    ));
                }
                if index + 1 < components.len() && !metadata.is_dir() {
                    return Err(format!(
                        "non-directory component in install path: {}",
                        candidate.display()
                    ));
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!("could not inspect install path {}: {error}", candidate.display()));
            }
        }
    }

    Ok(candidate)
}

/// Write data into an installation-relative path without following an
/// existing reparse point or truncating a pre-existing temporary file.
fn replace_file(root: &Path, relative: &Path, data: &[u8]) -> Result<(), String> {
    let path = safe_install_path(root, relative)?;
    let mut temporary_name = relative
        .file_name()
        .ok_or_else(|| format!("install path has no file name: {}", relative.display()))?
        .to_os_string();
    temporary_name.push(".blacksite-new");
    let temporary_relative = relative.with_file_name(temporary_name);
    let tmp = safe_install_path(root, &temporary_relative)?;

    {
        // create_new is exclusive: it refuses an existing file, hard link,
        // symlink, or reparse point instead of following/truncating it.
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|error| format!("could not create temporary file {}: {error}", tmp.display()))?;
        if let Err(error) = file.write_all(data).and_then(|_| file.sync_all()) {
            drop(file);
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("could not write temporary file {}: {error}", tmp.display()));
        }
    }

    let target_exists = match std::fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.is_file() => true,
        Ok(_) => {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("install target is not a regular file: {}", path.display()));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(error) => {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("could not inspect install target {}: {error}", path.display()));
        }
    };

    if !target_exists {
        return std::fs::rename(&tmp, &path).map_err(|error| {
            let _ = std::fs::remove_file(&tmp);
            format!("{}: {error}", path.display())
        });
    }

    // Never delete the working copy to make room for an update. Keep it as a
    // rollback file until the new file is in place; if replacement fails,
    // restore the previous version instead of leaving the install broken.
    let old = path.with_extension("old");
    match std::fs::symlink_metadata(&old) {
        Ok(_) => {
            if let Err(error) = std::fs::remove_file(&old) {
                let _ = std::fs::remove_file(&tmp);
                return Err(format!("could not remove previous rollback file {}: {error}", old.display()));
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("could not inspect previous rollback file {}: {error}", old.display()));
        }
    }

    if let Err(error) = std::fs::rename(&path, &old) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("{}: {error}", path.display()));
    }

    match std::fs::rename(&tmp, &path) {
        Ok(()) => {
            let _ = std::fs::remove_file(&old);
            Ok(())
        }
        Err(error) => {
            let restore = std::fs::rename(&old, &path);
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
            return match std::fs::rename(&probe, exe) {
                Ok(()) => Ok(()),
                Err(rename_error) => {
                    // A second rename can fail due to antivirus/indexer
                    // interference. Restore the executable by copying it;
                    // never report an unlocked file if only .probe remains.
                    match std::fs::copy(&probe, exe) {
                        Ok(_) => {
                            std::fs::remove_file(&probe).map_err(|cleanup_error| {
                                format!(
                                    "restored {} but could not remove temporary file {}: {cleanup_error}",
                                    exe.display(),
                                    probe.display()
                                )
                            })?;
                            Ok(())
                        }
                        Err(copy_error) => Err(format!(
                            "could not restore {} after lock check (rename: {rename_error}; copy: {copy_error}); original bytes remain at {}",
                            exe.display(),
                            probe.display()
                        )),
                    }
                }
            };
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
    let Some(current) = registry::read_string(STEAM_LINK_KEY, "")? else {
        return Ok(());
    };
    if !current.to_lowercase().contains(&dir.display().to_string().to_lowercase()) {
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
    match backup.filter(|value| !value.trim().is_empty()) {
        Some(old) => registry::set_string(STEAM_LINK_KEY, "", old.trim())
            .map_err(|error| format!("could not restore the previous steam:// handler: {error}"))?,
        None => registry::delete_tree(r"HKCU\Software\Classes\steam")
            .map_err(|error| format!("could not remove the BLACKSITE steam:// handler: {error}"))?,
    }
    Ok(())
}

fn start_menu_link() -> Result<PathBuf, String> {
    let base = std::env::var_os("APPDATA")
        .ok_or_else(|| "APPDATA is not available; cannot locate the Start Menu folder".to_string())?;
    if base.is_empty() {
        return Err("APPDATA is empty; cannot locate the Start Menu folder".into());
    }
    Ok(PathBuf::from(base).join(r"Microsoft\Windows\Start Menu\Programs\SteamInRust.lnk"))
}

fn desktop_dir() -> Result<PathBuf, String> {
    let out = powershell("[Environment]::GetFolderPath('Desktop')")?;
    let path = PathBuf::from(out.trim());
    if path.as_os_str().is_empty() {
        return Err("Windows did not return a Desktop directory".into());
    }
    Ok(path)
}

fn remove_shortcuts() -> Result<(), String> {
    remove_file_if_exists(&start_menu_link()?)?;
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
    use zip::ZipArchive;

    fn test_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("blacksite-installer-{name}-{}", std::process::id()))
    }

    #[test]
    fn replace_file_creates_and_replaces_without_losing_content() {
        let dir = test_path("replace");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("app.bin");

        replace_file(&dir, Path::new("app.bin"), b"old version").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"old version");

        replace_file(&dir, Path::new("app.bin"), b"new version").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"new version");
        assert!(!file.with_extension("old").exists());
        assert!(!dir.join("app.bin.blacksite-new").exists());

        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn wait_unlocked_restores_executable_after_probe() {
        let dir = test_path("wait-unlocked");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let executable = dir.join(APP_EXE);
        std::fs::write(&executable, b"executable bytes").unwrap();

        wait_unlocked(&executable, Duration::from_secs(1)).unwrap();

        assert_eq!(std::fs::read(&executable).unwrap(), b"executable bytes");
        assert!(!executable.with_extension("probe").exists());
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
    fn registry_missing_codes_only_ignore_absent_paths() {
        assert!(is_missing_registry_code(2));
        assert!(is_missing_registry_code(3));
        assert!(!is_missing_registry_code(5)); // ERROR_ACCESS_DENIED
        assert!(!is_missing_registry_code(87)); // ERROR_INVALID_PARAMETER
    }

    #[cfg(windows)]
    #[test]
    fn deleting_registry_tree_removes_the_named_root_key() {
        let key = format!(
            r"HKCU\Software\BLACKSITE-Registry-Test-{}",
            std::process::id()
        );
        registry::set_string(&key, "", "temporary test value").unwrap();
        assert_eq!(
            registry::read_string(&key, "").unwrap(),
            Some("temporary test value".to_string())
        );

        registry::delete_tree(&key).unwrap();

        assert_eq!(registry::read_string(&key, "").unwrap(), None);
    }

    #[test]
    fn embedded_payload_contains_required_files_when_available() {
        if !has_payload() {
            return;
        }
        let mut archive =
            ZipArchive::new(Cursor::new(PAYLOAD)).expect("embedded payload must be a ZIP");
        let names: Vec<String> = (0..archive.len())
            .map(|index| {
                archive
                    .by_index(index)
                    .expect("payload entry")
                    .name()
                    .to_string()
            })
            .collect();
        for required in [
            "steam-rs.exe",
            "steamclient64.dll",
            "steamclient.dll",
            "steamclient32.dll",
            "LICENSE",
            "LICENSE-MIT-HISTORICAL",
            "README.ru.md",
            "BLACKSITE_STATUS.md",
            "ROADMAP.md",
            "TESTING.md",
            "ARCHITECTURE.md",
            "BLACKSITE_CHANGELOG.md",
            "INSTALL.md",
            "TROUBLESHOOTING.md",
        ] {
            assert!(
                names.iter().any(|name| name == required),
                "payload is missing {required}"
            );
        }
    }

    #[cfg(unix)]
    fn create_directory_link(link: &Path, target: &Path) {
        std::os::unix::fs::symlink(target, link).unwrap();
    }

    #[cfg(windows)]
    fn create_directory_link(link: &Path, target: &Path) {
        let output = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "could not create test junction: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn safe_install_path_preserves_components_after_missing_directory() {
        let dir = test_path("missing-parent-path");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let relative = Path::new("nested/deeper/payload.bin");
        let actual = safe_install_path(&dir, relative).unwrap();
        let expected = dir.canonicalize().unwrap().join(relative);

        assert_eq!(
            actual, expected,
            "a missing parent must not truncate the remaining payload path"
        );

        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn replace_file_rejects_reparse_point_in_parent_directory() {
        let dir = test_path("reparse-parent");
        let outside = test_path("reparse-outside");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&outside);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::create_dir_all(&outside).unwrap();

        let linked_parent = dir.join("nested");
        create_directory_link(&linked_parent, &outside);

        let result = replace_file(&dir, Path::new("nested/payload.bin"), b"must stay inside");
        assert!(
            result.is_err(),
            "installation must reject writes through a nested symlink or junction"
        );
        assert!(
            !outside.join("payload.bin").exists(),
            "a reparse point must not redirect payload writes outside the install directory"
        );

        std::fs::remove_dir_all(&dir).unwrap();
        std::fs::remove_dir_all(&outside).unwrap();
    }

    #[test]
    fn replace_file_does_not_follow_a_preexisting_new_hard_link() {
        let dir = test_path("new-hard-link");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let destination = dir.join("app.bin");
        let temporary = destination.with_file_name("app.bin.blacksite-new");
        let unrelated = dir.join("unrelated.bin");
        std::fs::write(&unrelated, b"original unrelated data").unwrap();
        std::fs::hard_link(&unrelated, &temporary).unwrap();

        let result = replace_file(&dir, Path::new("app.bin"), b"replacement");
        assert!(
            result.is_err(),
            "an existing temporary path must not be opened or truncated"
        );
        assert_eq!(
            std::fs::read(&unrelated).unwrap(),
            b"original unrelated data",
            "the installer must not modify the target of an existing hard link"
        );

        std::fs::remove_dir_all(dir).unwrap();
    }

}
