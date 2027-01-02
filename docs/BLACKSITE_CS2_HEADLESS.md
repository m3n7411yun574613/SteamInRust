# BLACKSITE — CS2 headless Steam path

**Status:** experimental; Windows only  
**Scope:** CS2 (Steam AppID 730), when BLACKSITE itself starts the official Steam process.

## Launch sequence

1. BLACKSITE starts Valve's installed Steam client with `-silent`, waits for its active-process registration and signed-in session, then requests CS2 through `-applaunch 730`.
2. BLACKSITE waits until Steam reports the app as running.
3. After launch is confirmed, BLACKSITE enumerates the process tree rooted at the Steam PID from Steam's `ActiveProcess` registry key.
4. It requests termination only for `steamwebhelper.exe` descendants of that exact Steam process. It does not terminate `steam.exe`, the game, anti-cheat services, or unrelated WebHelper processes.
5. After a short settling interval it reports remaining WebHelper descendants and an aggregate memory snapshot.

BLACKSITE's game-side D3D11/D3D12 overlay hooks are disabled: the game DLL no longer starts the injected renderer or its input hooks. The desktop overlay window is also disabled in the first-release UI: its rendering calls and settings controls are removed from the desktop flow, and legacy saved preferences are forced off. The private overlay IPC module remains compiled because the Steam screenshots interface reports screenshot results through it; some internal overlay state is still retained for game lifecycle compatibility.

An already-running Steam session is left untouched. The trim is best-effort: Steam may recreate a browser helper, and the report exposes that result rather than repeatedly killing a process that the client may need.

## Memory accounting

The snapshot includes BLACKSITE and accessible processes in the Steam runtime allowlist (`steam.exe`, `steamwebhelper.exe`, `steamservice.exe`, `steamerrorreporter*.exe`, and `steammonitor.exe`). It excludes CS2 and unrelated applications.

Three sums are logged:

- **Private working set** (`PROCESS_MEMORY_COUNTERS_EX2::PrivateWorkingSetSize`): primary physical-RAM budget metric. This separates private resident pages from shared pages.
- **Working set** (`WorkingSetSize`): all resident pages; shared pages can be counted in more than one process.
- **Private commit** (`PrivateUsage`): memory committed to a process whether resident or paged out.

EX2 is supported on current Windows 10/11 builds. If the OS rejects EX2, BLACKSITE falls back to EX, keeps the other two metrics, and reports the private working-set metric as unavailable rather than substituting a different number. If Windows denies any process query, the total is incomplete. The Steam Client Service may be outside the Steam process tree and inaccessible to an unprivileged process, so the log must be checked before treating the figure as complete.

## Rollback

Set the environment variable `BLACKSITE_KEEP_STEAMWEBHELPER=1` before starting BLACKSITE to skip the one-shot helper termination. This does not change Steam authentication or game launch behavior.

## Constraints and validation

- Steam is still the official runtime required by CS2; this does not replace Steamworks or bypass VAC.
- Valve discontinued support for `-no-browser`; BLACKSITE does not pass that obsolete flag. Valve's announcement explains that it disabled most of the Steam UI, including Store, Community, Library, Friends and Chat: [Steam Client Beta announcement](https://steamcommunity.com/groups/SteamClientBeta/discussions/3/3710433479207750727/).
- The 150 MiB limit is a target, not a verified result. CI cannot measure a real signed-in Steam + CS2 session. Validation requires running a release build on Windows, starting CS2, recording the log snapshot, and checking whether WebHelper stays absent or is recreated.
- No Valve proprietary DLLs are copied into the repository. The installed, official Steam client remains responsible for authentication, Steamworks and VAC.
