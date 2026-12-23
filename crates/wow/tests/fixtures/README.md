# Fixtures

Real data comes from Balraj's own `WoWCombatLog` files. Every player GUID and name except the local player's is
replaced by aliases (`Player-0000-00000001`, `"Player1-Realm-EU"`), pets' owner GUIDs included.
Anonymizer: `anonymize.py` in the Hermes scratch folder, outside this repository. It maps each foreign player GUID
to `Player-0000-%08d` and each foreign name to `Player<N>-Realm-EU`, in order of first appearance; the local player
is the unit whose flags carry the MINE bit. After it ran, a search for every original GUID, every original name and
its first name found nothing in the output. The log format has no comment line, so provenance lives here.

Issues: <https://github.com/LordD9/replay-studio/issues/155>, <https://github.com/LordD9/replay-studio/issues/161>

| File | Kind | Source |
|---|---|---|
| `the-blinding-vale-10.txt.gz` | real, whole file | `WoWCombatLog` of 2026-08-19, build 12.1.0, one +10 The Blinding Vale cut from the evening's log (header, key, the 50 s after it), anonymized. The client reloaded inside the key, so the file opens mid-key. |
| `den-of-nalorakk-9-excerpt.txt.gz` | real, **excerpt** | `WoWCombatLog` of 2026-08-20, build 12.1.0, one +9 Den of Nalorakk, anonymized. Not the whole key: the headers, the reset and `CHALLENGE_MODE_START` lines, the `ENCOUNTER_START`/`ENCOUNTER_END` lines with their `COMBATANT_INFO`, the lines around the reconnect and around one death, in log order. Everything in between is cut, so counts of casts or damage mean nothing here. |
| `den-of-nalorakk-9.txt.gz` | real, **whole key** | The same +9 Den of Nalorakk of 2026-08-20 (build 12.1.0), logged from its start, whole: the excerpt above is cut from it. Added for #161, so the second review has a full run to check the first review's priorities against: 179 230 lines, anonymized by the same script as the others (81 players, 0 original GUIDs or names left in the output, checked against the map the script writes), 4 MB gzip. The local player is the one of the Blinding Vale key. |
| `advanced-logging-off-synthetic.txt` | **synthetic** | Written by hand for #155: a key logged with `ADVANCED_LOG_ENABLED,0`. Combat lines keep only the fields that exist without advanced logging. |
| `raid-between-keys-synthetic.txt` | **synthetic** | Written by a script for #156: what a raid writes between two keys (two headers, zone and map lines, one boss encounter, combat lines of the local player and a groupmate, no `CHALLENGE_MODE` line). The agent test glues it between the two real keys above, so a raid is in the log and must reach no upload. Real raid logs hold the same kinds of lines, millions of them. |
| `open-world-after-keys-synthetic.txt` | **synthetic** | Written for #156: a zone change to the capital and a few combat lines, glued after the last key. |

The agent's end-to-end test (`crates/agent/tests/wow_session.rs`) reads them in this order: Blinding Vale, raid, Den of Nalorakk excerpt, open world. The real evening they come from (1.7 GB) is not committed.
