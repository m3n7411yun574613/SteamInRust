# BLACKSITE — CS2 headless Steam path

**Status:** experimental; Windows only  
**Scope:** CS2 (Steam AppID 730), when BLACKSITE itself starts the official Steam process.

## Launch sequence

1. BLACKSITE starts Valve's installed Steam client with `-silent`, waits for its active-process registration and signed-in session, then requests CS2 through `-applaunch 730`.
2. BLACKSITE waits until Steam reports the app as running.
3. After launch is confirmed, BLACKSITE enumerates the process tree rooted at the Steam PID from Steam's `ActiveProcess` registry key.
4. It requests termination only for `steamwebhelper.exe` descendants of that exact Steam process. It does not terminate `steam.exe`, the game, anti-cheat services, or unrelated WebHelper processes.
5. After a short settling interval it reports remaining WebHelper descendants and an aggregate memory snapshot.

An already-running Steam session is left untouched. The trim is best-effort: Steam may recreate a browser helper, and the report exposes that result rather than repeatedly killing a process that the client may need.

## Memory accounting

The snapshot includes BLACKSITE and accessible processes in the Steam runtime allowlist (`steam.exe`, `steamwebhelper.exe`, `steamservice.exe`, `steamerrorreporter*.exe`, and `steammonitor.exe`). It excludes CS2 and unrelated applications.

Two sums are logged:

- **Private commit** (`PROCESS_MEMORY_COUNTERS_EX::PrivateUsage`): the primary 150 MiB budget metric.
- **Working set** (`WorkingSetSize`): resident pages; shared pages can be counted in more than one process.

If Windows denies a memory query, the process is reported as inaccessible and the total is marked incomplete. The Steam Client Service may be outside the Steam process tree and inaccessible to an unprivileged process, so the log must be checked before treating the figure as a complete system-wide total.

## Rollback

Set the environment variable `BLACKSITE_KEEP_STEAMWEBHELPER=1` before starting BLACKSITE to skip the one-shot helper termination. This does not change Steam authentication or game launch behavior.

## Constraints and validation

- Steam is still the official runtime required by CS2; this does not replace Steamworks or bypass VAC.
- Valve discontinued support for `-no-browser`; BLACKSITE does not pass that obsolete flag. Valve's announcement explains that it disabled most of the Steam UI, including Store, Community, Library, Friends and Chat: [Steam Client Beta announcement](https://steamcommunity.com/groups/SteamClientBeta/discussions/3/3710433479207750727/).
- The 150 MiB limit is a target, not a verified result. CI cannot measure a real signed-in Steam + CS2 session. Validation requires running a release build on Windows, starting CS2, recording the log snapshot, and checking whether WebHelper stays absent or is recreated.
- No Valve proprietary DLLs are copied into the repository. The installed, official Steam client remains responsible for authentication, Steamworks and VAC.
