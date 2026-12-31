//! Steam process-tree trimming and memory accounting for the headless CS2 path.
//!
//! This is deliberately narrow: it only terminates steamwebhelper.exe
//! descendants of the exact Steam PID BLACKSITE launched. It never touches a
//! Steam session that was already running before BLACKSITE launched the game,
//! and it never enumerates or terminates the game process.

use std::collections::{HashMap, HashSet};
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
    GetCurrentProcessId, GetExitCodeProcess, GetProcessId, OpenProcess, QueryFullProcessImageNameW,
    TerminateProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
};

const STILL_ACTIVE: u32 = 259;

/// An open process handle pins the kernel process object. Keeping it
/// open prevents a PID that exits during validation from silently referring
/// to an unrelated process when termination is attempted.
struct ProcessHandle {
    handle: HANDLE,
    close_on_drop: bool,
}

impl ProcessHandle {
    fn open(pid: u32, access: u32) -> Option<Self> {
        // SAFETY: OpenProcess returns an owned handle that is closed by Drop.
        let handle = unsafe { OpenProcess(access, 0, pid) };
        if handle.is_null() {
            None
        } else {
            Some(Self { handle, close_on_drop: true })
        }
    }

    /// Borrow the original process handle returned by std::process::Child.
    /// The Child must outlive this wrapper; this function is used synchronously.
    fn borrowed(handle: HANDLE) -> Option<Self> {
        if handle.is_null() {
            None
        } else {
            Some(Self { handle, close_on_drop: false })
        }
    }

    fn process_id(&self) -> Option<u32> {
        // SAFETY: the handle is valid for the lifetime of self.
        let pid = unsafe { GetProcessId(self.handle) };
        (pid != 0).then_some(pid)
    }

    fn is_running(&self) -> bool {
        let mut exit_code = 0u32;
        // SAFETY: the handle remains valid for the lifetime of self.
        unsafe { GetExitCodeProcess(self.handle, &mut exit_code) != 0 && exit_code == STILL_ACTIVE }
    }

    fn image_name(&self) -> Option<String> {
        let mut buffer = vec![0u16; 32_768];
        let mut length = buffer.len() as u32;
        // SAFETY: buffer is writable and length contains its capacity in UTF-16 code units.
        let ok = unsafe { QueryFullProcessImageNameW(self.handle, 0, buffer.as_mut_ptr(), &mut length) };
        if ok == 0 || length == 0 || length as usize > buffer.len() {
            return None;
        }
        let path = String::from_utf16_lossy(&buffer[..length as usize]);
        path.rsplit(|character| character == '/' || character == char::from(92))
            .next()
            .map(str::to_ascii_lowercase)
    }

    fn is_running_image(&self, expected_pid: u32, expected_name: &str) -> bool {
        self.is_running()
            && self.process_id() == Some(expected_pid)
            && self.image_name().is_some_and(|name| name.eq_ignore_ascii_case(expected_name))
    }

    fn terminate(&self) -> bool {
        // SAFETY: caller validated this exact open process handle immediately before termination.
        unsafe { TerminateProcess(self.handle, 0) != 0 }
    }
}

impl Drop for ProcessHandle {
    fn drop(&mut self) {
        if self.close_on_drop {
            // SAFETY: this wrapper uniquely owns the handle returned by OpenProcess.
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }
}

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

/// Depth of each process reachable from the Steam root. Building a
/// parent-to-children index avoids repeatedly scanning the full process list.
fn descendant_depths(entries: &[ProcessEntry], steam_pid: u32) -> HashMap<u32, usize> {
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for entry in entries {
        children.entry(entry.parent_pid).or_default().push(entry.pid);
    }

    let mut depths = HashMap::from([(steam_pid, 0usize)]);
    let mut pending = vec![steam_pid];
    while let Some(parent_pid) = pending.pop() {
        let parent_depth = depths[&parent_pid];
        if let Some(child_pids) = children.get(&parent_pid) {
            for child_pid in child_pids {
                if depths.contains_key(child_pid) {
                    continue;
                }
                depths.insert(*child_pid, parent_depth + 1);
                pending.push(*child_pid);
            }
        }
    }
    depths
}

/// Find every descendant PID of the Steam process, including nested CEF
/// renderer/GPU processes whose direct parent is another webhelper.
fn descendants(entries: &[ProcessEntry], steam_pid: u32) -> HashSet<u32> {
    descendant_depths(entries, steam_pid).into_keys().collect()
}

/// List WebHelper descendants deepest-first: nested CEF processes must exit
/// before their WebHelper parents, otherwise a fresh tree check can no longer
/// establish the remaining child's ancestry after its parent exits.
fn webhelper_pids_deepest_first(entries: &[ProcessEntry], steam_pid: u32) -> Vec<u32> {
    let depths = descendant_depths(entries, steam_pid);
    let mut helper_pids: Vec<(usize, u32)> = entries
        .iter()
        .filter(|entry| entry.name == "steamwebhelper.exe" && entry.pid != steam_pid)
        .filter_map(|entry| depths.get(&entry.pid).map(|depth| (*depth, entry.pid)))
        .collect();
    helper_pids.sort_unstable_by(|(depth_a, pid_a), (depth_b, pid_b)| {
        depth_b.cmp(depth_a).then_with(|| pid_a.cmp(pid_b))
    });
    helper_pids.into_iter().map(|(_, pid)| pid).collect()
}

/// Require both executable names and a live snapshot relationship. A PID
/// still present in an old candidate list is not enough: after PID reuse, the
/// new process must still be a WebHelper descendant of the expected Steam PID.
fn is_webhelper_descendant(entries: &[ProcessEntry], steam_pid: u32, helper_pid: u32) -> bool {
    if steam_pid == helper_pid {
        return false;
    }
    let steam_is_present = entries.iter().any(|entry| entry.pid == steam_pid && entry.name == "steam.exe");
    let helper_is_present = entries.iter().any(|entry| entry.pid == helper_pid && entry.name == "steamwebhelper.exe");
    steam_is_present && helper_is_present && descendants(entries, steam_pid).contains(&helper_pid)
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
pub fn trim_webhelpers_and_measure(steam_pid: u32, steam_handle: HANDLE) -> SteamTrimReport {
    let mut report = SteamTrimReport::default();
    let Some(steam_process) = ProcessHandle::borrowed(steam_handle) else {
        tracing::warn!("Steam memory audit: the original Steam process handle is unavailable");
        return report;
    };
    if !steam_process.is_running_image(steam_pid, "steam.exe") {
        tracing::warn!("Steam memory audit: the selected PID is not a running steam.exe");
        return report;
    }

    let Some(entries) = processes() else {
        tracing::warn!("Steam memory audit: Toolhelp process snapshot failed");
        return report;
    };
    if !entries.iter().any(|entry| entry.pid == steam_pid && entry.name == "steam.exe") {
        tracing::warn!("Steam memory audit: Steam PID is absent from the process snapshot");
        return report;
    }
    // The webhelper process can own nested CEF processes. Terminating every
    // matching descendant is intentional; Steam's own main process is not.
    let helper_pids = webhelper_pids_deepest_first(&entries, steam_pid);
    for pid in helper_pids {
        // Open both query and terminate rights, then validate the image through
        // this handle. The handle pins the process object even if the numeric
        // PID is later recycled.
        let Some(process) = ProcessHandle::open(
            pid,
            PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION,
        ) else {
            continue;
        };
        if !process.is_running_image(pid, "steamwebhelper.exe")
            || !steam_process.is_running_image(steam_pid, "steam.exe")
        {
            continue;
        }

        // Rebuild the parent tree immediately before termination. This rejects
        // a PID that now belongs to an unrelated process or another Steam tree.
        let Some(current_entries) = processes() else {
            continue;
        };
        if !is_webhelper_descendant(&current_entries, steam_pid, pid) {
            continue;
        }
        // Recheck the already-open handles after the snapshot. If either
        // process exited while we were checking, do not act on its PID.
        if process.is_running_image(pid, "steamwebhelper.exe")
            && steam_process.is_running_image(steam_pid, "steam.exe")
            && process.terminate()
        {
            report.terminated_webhelpers += 1;
        }
    }

    // Give the process table a moment to reflect termination. Steam may
    // respawn a helper; the follow-up count makes that behavior observable.
    thread::sleep(Duration::from_millis(700));
    if !steam_process.is_running_image(steam_pid, "steam.exe") {
        tracing::warn!("Steam memory audit: the launched Steam process exited before measurement");
        return report;
    }
    let Some(after) = processes() else {
        tracing::warn!("Steam memory audit: process snapshot failed after helper trim");
        return report;
    };
    if !after.iter().any(|entry| entry.pid == steam_pid && entry.name == "steam.exe") {
        tracing::warn!("Steam memory audit: Steam PID is absent from the post-trim snapshot");
        return report;
    }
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

    #[test]
    fn nested_webhelpers_are_ordered_before_their_parents() {
        let entries = vec![
            ProcessEntry { pid: 100, parent_pid: 1, name: "steam.exe".into() },
            ProcessEntry { pid: 300, parent_pid: 100, name: "steamwebhelper.exe".into() },
            ProcessEntry { pid: 150, parent_pid: 300, name: "steamwebhelper.exe".into() },
            ProcessEntry { pid: 250, parent_pid: 150, name: "steamwebhelper.exe".into() },
            ProcessEntry { pid: 400, parent_pid: 100, name: "steamwebhelper.exe".into() },
        ];
        assert_eq!(
            webhelper_pids_deepest_first(&entries, 100),
            vec![250, 150, 300, 400]
        );
    }

    #[test]
    fn webhelper_candidate_must_be_descendant_of_the_expected_steam_process() {
        let entries = vec![
            ProcessEntry { pid: 10, parent_pid: 1, name: "steam.exe".into() },
            ProcessEntry { pid: 11, parent_pid: 10, name: "steamwebhelper.exe".into() },
            ProcessEntry { pid: 12, parent_pid: 11, name: "steamwebhelper.exe".into() },
            ProcessEntry { pid: 20, parent_pid: 1, name: "steamwebhelper.exe".into() },
            ProcessEntry { pid: 30, parent_pid: 1, name: "steam.exe".into() },
            ProcessEntry { pid: 31, parent_pid: 30, name: "steamwebhelper.exe".into() },
        ];
        assert!(is_webhelper_descendant(&entries, 10, 12));
        assert!(!is_webhelper_descendant(&entries, 10, 20));
        assert!(!is_webhelper_descendant(&entries, 10, 31));
        assert!(!is_webhelper_descendant(&entries, 10, 10));
    }

    #[test]
    fn rejects_a_candidate_pid_reused_by_an_unrelated_process() {
        let entries = vec![
            ProcessEntry { pid: 10, parent_pid: 1, name: "steam.exe".into() },
            ProcessEntry { pid: 11, parent_pid: 1, name: "notepad.exe".into() },
        ];
        assert!(!is_webhelper_descendant(&entries, 10, 11));
    }

    #[test]
    fn rejects_webhelper_when_the_expected_steam_pid_is_reused() {
        let entries = vec![
            ProcessEntry { pid: 10, parent_pid: 1, name: "explorer.exe".into() },
            ProcessEntry { pid: 11, parent_pid: 10, name: "steamwebhelper.exe".into() },
        ];
        assert!(!is_webhelper_descendant(&entries, 10, 11));
    }
}
