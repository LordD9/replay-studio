# UX audit, December 2026

Every journey was walked in English and French, at 1440 px and 1024 px, in a browser against a mock API: first visit of the server (setup, login), first run of the Windows app in both modes, the match list with 0, 1, 6 and 50 matches, a match with its video, timeline and coaching, the account pages, and the error cases (server unreachable, session or token revoked, video processing, video missing, match not found). The Windows app was shot in Chrome with `__TAURI_INTERNALS__` stubbed.

Each line names the problem, the screen before and the screen after. Screens are in [`ux-audit/`](ux-audit/), named `<language>-<width>-<journey>.png`. The fix commit names the line.

## Consistency

Same thing, different look or behaviour.

- **C1** Login and setup cards have a pink left stripe, no other card has one. Rule now: a stripe marks a status tone only (good, info, warn, critical). [before](ux-audit/before/en-1440-03-login.png) [after](ux-audit/after/en-1440-03-login.png)
- **C2** Team 1 players are bordered boxes, team 2 players fade out in a gradient. [before](ux-audit/before/en-1440-12-match.png) [after](ux-audit/after/en-1440-12-match.png)
- **C3** The timeline paints chapters by tone (blue, amber, green) and fights by importance (blue, amber, red): blue and amber mean two things on the same strip. [before](ux-audit/before/en-1440-12-match.png) [after](ux-audit/after/en-1440-12-match.png)
- **C4** Empty state titles: "No recording yet." ends with a period, the others do not. [before](ux-audit/before/en-1440-18-match-no-recording.png) [after](ux-audit/after/en-1440-18-match-no-recording.png)
- **C5** Account pages place their hint differently: inside the card on Change password, above it on Devices. [before](ux-audit/before/en-1440-24-password.png) [after](ux-audit/after/en-1440-24-password.png)
- **C6** A revoked device is struck through instead of carrying a status badge like results and tones. [before](ux-audit/before/en-1440-27-devices.png) [after](ux-audit/after/en-1440-27-devices.png)
- **C7** The new token card is amber (warn) but its warning text is red (critical). [before](ux-audit/before/fr-1440-29-devices-new-token.png) [after](ux-audit/after/fr-1440-29-devices-new-token.png)
- **C8** "Token refused" in the Windows app offers an inline link, every other error state offers a button. [before](ux-audit/before/fr-1440-51-d-token-revoked.png) [after](ux-audit/after/fr-1440-51-d-token-revoked.png)
- **C9** The same act is "Log in" on the web and "Sign in to the server" in the Windows app. [before](ux-audit/before/en-1440-41-d-wizard-remote.png) [after](ux-audit/after/en-1440-41-d-wizard-remote.png)
- **C10** The Game column repeats "Dawn of War IV" on every row, and the game filter offers one game. [before](ux-audit/before/en-1440-08-list-six.png) [after](ux-audit/after/en-1440-08-list-six.png)
- **C11** A disabled primary button looks like a dimmed enabled one (Add a device, Connect). [before](ux-audit/before/en-1440-27-devices.png) [after](ux-audit/after/en-1440-27-devices.png)

## Clarity

Labels, wording, missing feedback.

- **L1** An unknown map and mode show "Unknown" twice in bold, and an unfinished match shows "0" fights as if it were data. [before](ux-audit/before/en-1440-08-list-six.png) [after](ux-audit/after/en-1440-08-list-six.png)
- **L2** The server's empty list tells to send the log with `REPLAY_STUDIO_TOKEN`, which opens nothing once the account exists, and has no button. [before](ux-audit/before/en-1440-06-list-zero.png) [after](ux-audit/after/en-1440-06-list-zero.png)
- **L3** The Windows app's empty list has no button. [before](ux-audit/before/en-1440-48-d-list-local-zero.png) [after](ux-audit/after/en-1440-48-d-list-local-zero.png)
- **L4** A server that does not answer shows the browser's "Failed to fetch", in English in the French UI. [before](ux-audit/before/fr-1440-32-server-unreachable.png) [after](ux-audit/after/fr-1440-32-server-unreachable.png)
- **L5** An unknown match shows "Something went wrong", the server's English words and a "Try again" that cannot help. [before](ux-audit/before/en-1440-21-match-not-found.png) [after](ux-audit/after/en-1440-21-match-not-found.png)
- **L6** "Try again" shows no progress while it retries. [before](ux-audit/before/en-1440-20-match-error.png) [after](ux-audit/after/en-1440-20-match-error.png)
- **L7** A recording whose file is missing leaves a black player and no message. [before](ux-audit/before/en-1440-17-match-video-missing.png) [after](ux-audit/after/en-1440-17-match-video-missing.png)
- **L8** "Processing the recording" is small muted text under the video, below the fold. [before](ux-audit/before/en-1440-15-match-raw.png) [after](ux-audit/after/en-1440-15-match-raw.png)
- **L9** The keyboard hint under the video is small and low contrast. [before](ux-audit/before/en-1440-12-match.png) [after](ux-audit/after/en-1440-12-match.png)
- **L10** "No review yet" shows an API route to a player and no way to get a review. [before](ux-audit/before/en-1440-15-match-raw.png) [after](ux-audit/after/en-1440-15-match-raw.png)
- **L11** A session that ends while browsing drops the player on the login page with no word of why. [before](ux-audit/before/en-1440-33-session-revoked.png) [after](ux-audit/after/en-1440-33-session-revoked.png)
- **L12** Settings of a connected PC show an empty sign-in form and a disabled Connect: nothing says the PC is connected. [before](ux-audit/before/en-1440-49-d-settings.png) [after](ux-audit/after/en-1440-49-d-settings.png)
- **L13** The pairing result shows under "Advanced", far from the Connect button it answers. [before](ux-audit/before/fr-1440-42-d-wizard-paired.png) [after](ux-audit/after/fr-1440-42-d-wizard-paired.png)
- **L14** The revoke confirmation does not say what the device loses. [before](ux-audit/before/en-1440-28-devices-revoke.png) [after](ux-audit/after/en-1440-28-devices-revoke.png)
- **L15** Login shows a server command to every player, with no word for a Docker install. [before](ux-audit/before/en-1440-03-login.png) [after](ux-audit/after/en-1440-03-login.png)
- **L16** "Add a device" is disabled while the name is empty, with no explanation. [before](ux-audit/before/en-1440-27-devices.png) [after](ux-audit/after/en-1440-27-devices.png)
- **L17** Coaching is in English while the UI is in French: the agent does not know the player's language. [before](ux-audit/before/fr-1440-12-match.png)
- **L18** The account button's accessible name, "Account taurine", does not contain its visible text "T taurine" (axe `label-content-name-mismatch`, serious, every signed-in page). [before](ux-audit/before/axe.json) [after](ux-audit/after/axe.json)
- **L19** Loading skeletons put `aria-label` on a `div` with no role (axe `aria-prohibited-attr`, serious). [before](ux-audit/before/en-1440-10-list-loading.png) [after](ux-audit/after/en-1440-10-list-loading.png)
- **L20** The timeline's two rows of marks have no label. [before](ux-audit/before/en-1440-12-match.png) [after](ux-audit/after/en-1440-12-match.png)

## Layout

Alignment, spacing, overflow, truncation, French strings.

- **Y1** At 1024 px the match table overflows: Result, Duration and Fights hide behind a horizontal scroll. [before](ux-audit/before/fr-1024-09-list-fifty.png) [after](ux-audit/after/fr-1024-09-list-fifty.png)
- **Y2** In the Players cell, "vs" starts a wrapped line and 2v2 teams break unevenly. [before](ux-audit/before/fr-1024-09-list-fifty.png) [after](ux-audit/after/fr-1024-09-list-fifty.png)
- **Y3** At 1024 px team 2 drops under the scoreboard's centre at full width. [before](ux-audit/before/fr-1024-12-match.png) [after](ux-audit/after/fr-1024-12-match.png)
- **Y4** The sticky Save button of the settings floats over the fields at the right edge. [before](ux-audit/before/en-1440-49-d-settings.png) [after](ux-audit/after/en-1440-49-d-settings.png)
- **Y5** An unfinished match shows an empty timeline with its legend. [before](ux-audit/before/fr-1440-19-match-incomplete.png) [after](ux-audit/after/fr-1440-19-match-incomplete.png)
- **Y6** The wizard prints "Step 1 of 4: Server" under a stepper that already says it. [before](ux-audit/before/fr-1440-40-d-wizard-1.png) [after](ux-audit/after/fr-1440-40-d-wizard-1.png)
- **Y7** The French typography test reads the dictionary only: text composed in a component is never checked. "Mot de passe oublié ?" itself is right (U+202F before "?"). [before](ux-audit/before/fr-1440-04-login-wrong.png)

## Flow

Too many steps, dead ends, no way back.

- **F1** During the first run, the header links to Matches and Settings, which only bounce back to the setup. [before](ux-audit/before/fr-1440-40-d-wizard-1.png) [after](ux-audit/after/fr-1440-40-d-wizard-1.png)
- **F2** 50 matches cannot be sorted or filtered by result: the only filter is the game. [before](ux-audit/before/fr-1024-09-list-fifty.png) [after](ux-audit/after/en-1440-11-list-filter.png)
- **F3** The remote step of the wizard has two primary buttons, Connect and Next. [before](ux-audit/before/en-1440-43-d-wizard-wrong.png) [after](ux-audit/after/en-1440-43-d-wizard-wrong.png)
- **F4** The callout under the video repeats the active chapter card of the coaching panel. [before](ux-audit/before/en-1440-13-match-chapter.png) [after](ux-audit/after/en-1440-13-match-chapter.png)
- **F5** The new token's main act is Copy, yet Done is the primary button. [before](ux-audit/before/fr-1440-29-devices-new-token.png) [after](ux-audit/after/fr-1440-29-devices-new-token.png)

## Rules now checked by tests

- One primary button per page, in English and French (`ui/src/pages.test.tsx`).
- Every button and link has an accessible name, and axe finds no serious or critical violation on any page (same file, jsdom; the browser run is in `ux-audit/after/axe.json`).
- No user-visible text outside the dictionaries (`conventions.test.ts`, unchanged).
- French typography on every rendered French page, not only on the dictionary (`pages.test.tsx`).
- No colour or length outside the tokens (`conventions.test.ts`, unchanged).
