//! Steam process-tree trimming and memory accounting for the headless CS2 path.
//!
//! This is deliberately narrow: it only terminates steamwebhelper.exe
//! descendants of the exact Steam PID BLACKSITE launched. It never touches a
//! Steam session that was already running before BLACKSITE launched the game,
//! and it never enumerates or terminates the game process.

use std::collections::HashSet;
use std::mem::size_of;
use std::thread;
use std::time::Duration;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
    TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX, PROCESS_MEMORY_COUNTERS_EX2};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, TerminateProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_TERMINATE,
};

#[derive(Debug, Clone)]
struct ProcessEntry {
    pid: u32,
    parent_pid: u32,
    name: String,
}

#[derive(Debug, Default)]
pub struct SteamTrimReport {
    /// steamwebhelper.exe processes successfully asked to exit.
    pub terminated_webhelpers: usize,
    /// steamwebhelper.exe descendants still visible after the trim attempt.
    pub remaining_webhelpers: usize,
    /// BLACKSITE plus accessible Steam runtime processes included in totals.
    pub measured_processes: usize,
    /// Processes we could identify but could not query for memory.
    pub inaccessible_processes: usize,
    /// Sum of process working sets. Shared pages may be counted more than once.
    pub working_set_bytes: u64,
    /// Sum of private resident pages. This is the primary physical-RAM budget metric.
    pub private_working_set_bytes: Option<u64>,
    /// Sum of private committed memory, regardless of residency.
    pub private_commit_bytes: u64,
}

fn processes() -> Option<Vec<ProcessEntry>> {
    // SAFETY: snapshot handle and PROCESSENTRY32W are used only with the
    // documented Toolhelp process enumeration functions.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE || snapshot.is_null() {
            return None;
        }

        let mut result = Vec::new();
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;

        if Process32FirstW(snapshot, &mut entry) != 0 {
            loop {
                let end = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(entry.szExeFile.len());
                result.push(ProcessEntry {
                    pid: entry.th32ProcessID,
                    parent_pid: entry.th32ParentProcessID,
                    name: String::from_utf16_lossy(&entry.szExeFile[..end]).to_ascii_lowercase(),
                });
                if Process32NextW(snapshot, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snapshot);
        Some(result)
    }
}

/// Find every descendant PID of the Steam process, including nested CEF
/// renderer/GPU processes whose direct parent is another webhelper.
fn descendants(entries: &[ProcessEntry], steam_pid: u32) -> HashSet<u32> {
    let mut tree = HashSet::from([steam_pid]);
    loop {
        let previous = tree.len();
        for entry in entries {
            if tree.contains(&entry.parent_pid) {
                tree.insert(entry.pid);
            }
        }
        if tree.len() == previous {
            break;
        }
    }
    tree
}

fn is_steam_runtime(name: &str) -> bool {
    matches!(
        name,
        "steam.exe"
            | "steamwebhelper.exe"
            | "steamservice.exe"
            | "steamerrorreporter.exe"
            | "steamerrorreporter64.exe"
            | "steammonitor.exe"
    )
}

fn process_memory(pid: u32) -> Option<(u64, Option<u64>, u64)> {
    // GetProcessMemoryInfo accepts PROCESS_QUERY_LIMITED_INFORMATION on
    // supported Windows versions. Prefer EX2, which exposes private resident
    // pages; fall back to EX if the OS does not support that extension.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }

        let mut extended = PROCESS_MEMORY_COUNTERS_EX2::default();
        extended.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32;
        let extended_ok = K32GetProcessMemoryInfo(
            process,
            (&mut extended as *mut PROCESS_MEMORY_COUNTERS_EX2).cast(),
            extended.cb,
        );
        if extended_ok != 0 {
            CloseHandle(process);
            return Some((
                extended.WorkingSetSize as u64,
                Some(extended.PrivateWorkingSetSize as u64),
                extended.PrivateUsage as u64,
            ));
        }

        let mut counters = PROCESS_MEMORY_COUNTERS_EX::default();
        counters.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        let fallback_ok = K32GetProcessMemoryInfo(
            process,
            (&mut counters as *mut PROCESS_MEMORY_COUNTERS_EX).cast(),
            counters.cb,
        );
        CloseHandle(process);
        (fallback_ok != 0).then_some((
            counters.WorkingSetSize as u64,
            None,
            counters.PrivateUsage as u64,
        ))
    }
}

/// Terminate only CEF helpers that belong to the Steam process we started,
/// then take a fresh process/memory snapshot. The game process is excluded.
pub fn trim_webhelpers_and_measure(steam_pid: u32) -> SteamTrimReport {
    let Some(entries) = processes() else {
        tracing::warn!("Steam memory audit: Toolhelp process snapshot failed");
        return SteamTrimReport::default();
    };
    let tree = descendants(&entries, steam_pid);
    let mut report = SteamTrimReport::default();

    // The webhelper process can own nested CEF processes. Terminating every
    // matching descendant is intentional; Steam's own main process is not.
    let mut helper_pids: Vec<u32> = entries
        .iter()
        .filter(|p| tree.contains(&p.pid) && p.pid != steam_pid && p.name == "steamwebhelper.exe")
        .map(|p| p.pid)
        .collect();
    helper_pids.sort_unstable();
    for pid in helper_pids {
        // SAFETY: each PID came from the current process snapshot and is
        // opened with PROCESS_TERMINATE only; no memory is read or modified.
        unsafe {
            let process: HANDLE = OpenProcess(PROCESS_TERMINATE, 0, pid);
            if !process.is_null() {
                if TerminateProcess(process, 0) != 0 {
                    report.terminated_webhelpers += 1;
                }
                CloseHandle(process);
            }
        }
    }

    // Give the process table a moment to reflect termination. Steam may
    // respawn a helper; the follow-up count makes that behavior observable.
    thread::sleep(Duration::from_millis(700));
    let Some(after) = processes() else {
        tracing::warn!("Steam memory audit: process snapshot failed after helper trim");
        return report;
    };
    let after_tree = descendants(&after, steam_pid);
    report.remaining_webhelpers = after
        .iter()
        .filter(|p| after_tree.contains(&p.pid) && p.pid != steam_pid && p.name == "steamwebhelper.exe")
        .count();

    let current_pid = unsafe { GetCurrentProcessId() };
    let mut measured = HashSet::new();
    for entry in &after {
        // The Steam Client Service can be hosted outside steam.exe's process
        // tree. Include its exact executable name when visible, but never the
        // game or arbitrary third-party processes.
        let is_blacksite = entry.pid == current_pid;
        let is_steam = (after_tree.contains(&entry.pid) || entry.name == "steamservice.exe")
            && is_steam_runtime(&entry.name);
        if is_blacksite || is_steam {
            measured.insert(entry.pid);
        }
    }

    let mut private_working_set = 0u64;
    let mut private_working_set_complete = true;
    for pid in measured {
        match process_memory(pid) {
            Some((working_set, private_resident, private_commit)) => {
                report.measured_processes += 1;
                report.working_set_bytes += working_set;
                report.private_commit_bytes += private_commit;
                if let Some(bytes) = private_resident {
                    private_working_set += bytes;
                } else {
                    private_working_set_complete = false;
                }
            }
            None => {
                report.inaccessible_processes += 1;
                private_working_set_complete = false;
            }
        }
    }
    if private_working_set_complete {
        report.private_working_set_bytes = Some(private_working_set);
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_nested_steam_descendants_without_crossing_into_unrelated_processes() {
        let entries = vec![
            ProcessEntry { pid: 10, parent_pid: 1, name: "steam.exe".into() },
            ProcessEntry { pid: 11, parent_pid: 10, name: "steamwebhelper.exe".into() },
            ProcessEntry { pid: 12, parent_pid: 11, name: "steamwebhelper.exe".into() },
            ProcessEntry { pid: 20, parent_pid: 1, name: "steamwebhelper.exe".into() },
        ];
        let tree = descendants(&entries, 10);
        assert!(tree.contains(&10));
        assert!(tree.contains(&11));
        assert!(tree.contains(&12));
        assert!(!tree.contains(&20));
    }

    #[test]
    fn runtime_allowlist_excludes_games() {
        assert!(is_steam_runtime("steamwebhelper.exe"));
        assert!(is_steam_runtime("steam.exe"));
        assert!(!is_steam_runtime("cs2.exe"));
    }
}
