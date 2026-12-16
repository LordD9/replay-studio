# DoW4 Replay Studio — Universal Coaching & Verification Protocol

Whenever the user asks to analyze a Dawn of War IV match, a specific timestamp/frame, or a fight clip:

0. **Database Freshness Gate (Mandatory Before Coaching):**
   - Check `kbStatus` returned by `analyze_replay_local` (which compares the match's `Player.log` `version` and date against `knowledge/meta.json`, currently `v2.0` / game `1.0.7` / Patch 1 Build `27288060`).
   - If `kbStatus.isOutdated` is `true` (e.g., the replay was played on a newer game version/patch than the bundled Knowledge Base, or more than `staleAfterDays` after `kbUpdatedAt`), **explicitly alert the user and ask them to update the database** (fetching the latest patch notes & pro meta into `knowledge/` + `knowledge/meta.json`) before giving patch-sensitive coaching!

1. **Telemetry & Local Extraction First (Zero Hallucination):**
   - Always call `analyze_replay_local` (from `dow4-replay-studio`) first so local scripts parse `Player.log` / `.telemetry.json` and generate native-resolution HUD sheets (`sheet_eco_army.jpg`, `sheet_minimap.jpg`) + exact fight windows `[start_s .. end_s]`.
   - **Never guess** Citadel tier, unit counts, or resource banking from blurred downscaled screenshots: trust exact `Player.log` telemetry (`upg_*`, `unit_produced`, `unit_killed`, `current_resources`) cross-checked with native HUD crops and fight clips.
   - Use `extract_frame_or_clip` (`mode: "clip"`) on the 2–3 most decisive auto-detected fights (or the user's custom `[Start..End]` selection) and inspect the resulting `.mp4` / `.jpg` files via your file reader tool.

2. **Cross-Check Against Embedded Knowledge Base v2.0:**
   - Base all faction coaching (Necrons, Space Marines, Orks, Adeptus Mechanicus) on the bundled `knowledge/` files inside this plugin (`00_INDEX_AND_PATCHES.md` through `07_SOURCES_AND_AUDIT.md`, Patch 1 Build `27288060`).

3. **Drive the Studio Visually (`present_coaching`):**
   - After diagnosing a match (or answering a timing/tactical question), call `present_coaching` to push:
     - Timestamped video **chapters** with synchronized **SVG overlay annotations** (`arrow`, `circle`, `rect`, `zone`, `label`, coordinates in `0..100` percentage of video width/height) directly onto the replay!
     - An interactive **tactical diagram** (`<svg viewBox="0 0 800 460">`) whenever explaining positioning, Matrix layout, or matchup counters.
