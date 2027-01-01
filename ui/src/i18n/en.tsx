import type { ReactNode } from "react";
import { capitalise } from "../format";
import type { Item } from "../games";

/** The source language. `fr.tsx` must give every key the same shape, or `tsc` fails. */
export const en = {
  app: {
    name: "Replay Studio",
    nav: "Main",
    replays: "Replays",
    settings: "Settings",
    media: "Media",
    mcp: "AI assistant",
    uploads: "Uploads",
    language: "Language",
    game: "Game",
  },
  common: {
    loading: "Loading",
    unknown: "Unknown",
    unknownDate: "Unknown date",
    none: "–",
    vs: "vs",
    you: "You",
    ai: "AI",
    dismiss: "Dismiss",
    notifications: "Notifications",
    errorTitle: "Something went wrong",
    retry: "Try again",
    retrying: "Trying again",
  },
  errors: {
    unreachableTitle: "The server does not answer",
    unreachable:
      "Check that it is on and that this PC can reach it, then try again. A server that sleeps can take up to 2 minutes to wake.",
    server: "The server could not answer. It said:",
  },
  notFound: {
    title: "Page not found",
    body: "This page does not exist, or it moved.",
    action: "All replays",
  },
  auth: {
    desktopTitle: "Access refused",
    desktopRefused:
      "The server refused the token of this PC: it was revoked, or the server was reset. Connect this PC again in the settings.",
    desktopFix: "Connect again",
    desktopEnvironment: (command: ReactNode) => (
      <>
        The server refused the token of this PC. It comes from the REPLAY_STUDIO_TOKEN environment
        variable, which goes before the token from “Connect”. Remove it in PowerShell with {command}
        , then quit Replay Studio from the tray and start it again.
      </>
    ),
    username: "Username",
    password: "Password",
    newPassword: "New password",
    confirmPassword: "Confirm the password",
    strength: {
      too_short: "At least 8 characters.",
      weak: "Weak. Make it longer, or mix capitals, digits and symbols.",
      fair: "Fair. A few more characters make it strong.",
      strong: "Strong.",
    },
    problem: {
      username: "Enter a username.",
      too_short: "The password needs at least 8 characters.",
      mismatch: "The two passwords differ.",
    },
    tooMany: (wait: string) => `Too many failed attempts. Try again in ${wait}.`,
    tooManyLater: "Too many failed attempts. Try again later.",
  },
  login: {
    title: "Log in",
    hint: "Log in to see your replays.",
    submit: "Log in",
    submitting: "Logging in",
    wrong: "Wrong username or password.",
    sessionEnded: "Your session ended. Log in again to pick up where you were.",
    help: "Need help?",
    forgot: (docker: ReactNode, plain: ReactNode) => (
      <>
        Forgot your password? Ask whoever runs the server. With Docker, they run {docker}. Without
        Docker, {plain}. The command prints a new password.
      </>
    ),
  },
  setup: {
    title: "Create the admin account",
    hint: "First run. This account owns the replays and adds the other devices.",
    bootstrap: "Server token",
    bootstrapHint: (variable: ReactNode) => (
      <>The value of {variable} on the server. It works only until this account exists.</>
    ),
    submit: "Create the account",
    submitting: "Creating",
    refused: "The server refused this token. Copy REPLAY_STUDIO_TOKEN from the server again.",
    noBootstrap:
      "This server has no REPLAY_STUDIO_TOKEN. Set it, restart the server, then come back here.",
    taken: "An account already exists on this server.",
    toLogin: "Log in instead",
  },
  account: {
    menu: "(account)",
    signedInAs: "Signed in as",
    password: "Change password",
    devices: "Devices",
    games: "Games",
    logOut: "Log out",
  },
  gamesPage: {
    hint: "The games this server lists: the replay list, and the game switcher in the header once there are two. A game you turn off keeps its replays.",
    save: "Save the games",
    saving: "Saving",
    saved: "Games saved.",
    themeTitle: "Theme",
    themeHint:
      "The look of the whole app. Glass frosts surfaces over the neon colours. Sakura pairs light porcelain with deep petal accents. Neon is flat and dark. Grimdark uses charcoal and bone. High fantasy uses parchment and jewel tones.",
    themeLegend: "Theme",
    themeSaved: "Theme saved.",
    accentTitle: "Colour",
    accentHint:
      "The colour each game wears across the app. It applies as soon as you pick it, and pink is the default.",
    accentSaved: "Colour saved.",
    accentOption: (colour: string, game: string) => `${colour}, ${game}`,
  },
  themes: {
    glass: { name: "Glass", description: "Frosted panels over the neon colours." },
    neon: { name: "Neon", description: "Flat dark panels, neon accents." },
    grimdark: {
      name: "Grimdark",
      description: "Charcoal surfaces, bone text and muted heraldic colours.",
    },
    "high-fantasy": {
      name: "High fantasy",
      description: "Parchment surfaces, jewel accents and engraved display type.",
    },
    sakura: { name: "Sakura", description: "Light porcelain panels with deep petal accents." },
  },
  accents: {
    pink: "Pink",
    gold: "Gold",
    blue: "Blue",
    green: "Green",
    red: "Red",
    violet: "Violet",
  },
  password: {
    title: "Change password",
    hint: "Other browsers logged in to this account are logged out. Device tokens keep working.",
    current: "Current password",
    submit: "Change password",
    submitting: "Changing",
    wrong: "The current password is wrong.",
    done: "Password changed.",
  },
  devices: {
    title: "Devices",
    hint: "Each PC or script that sends replays has its own token. A revoked token stops working at once.",
    add: "Add a device",
    addHint:
      "For a script or the command line agent. The Windows app gets its token when you connect it.",
    addFromBrowser: "To add a device, log in to the server from a browser.",
    name: "Device name",
    nameExample: "Gaming PC",
    nameMissing: "Enter a name for the device.",
    adding: "Adding",
    created: (date: string) => `Created ${date}`,
    lastUsed: (date: string) => `Last used ${date}`,
    neverUsed: "Never used",
    revoke: "Revoke",
    revokeNamed: (name: string) => `Revoke ${name}`,
    revokeConfirm: (name: string) =>
      `Revoke ${name}? Its token stops working at once: it can no longer send replays until you add it again. Replays it already sent stay.`,
    cancel: "Cancel",
    revokeYes: "Revoke the token",
    revoking: "Revoking",
    revokedToast: (name: string) => `${name} revoked.`,
    revokedTitle: "Revoked",
    revokedBadge: "Revoked",
    revokedOn: (date: string) => `Revoked ${date}`,
    emptyTitle: "No device yet",
    empty: "The Windows app adds itself here when you connect it to this server.",
    token: {
      title: (name: string) => `Token for ${name}`,
      warning: "Copy it now. It will not be shown again.",
      label: "Device token",
      copy: "Copy",
      copied: "Token copied.",
      copyFailed: "Copy failed. Select the token and copy it by hand.",
      done: "Done",
    },
  },
  mcp: {
    title: "AI assistant",
    hint: "Connect an AI assistant to Replay Studio over MCP. It can list your replays, read one in full, fetch the coaching notes for its matchup and save a review that shows over the video.",
    url: "MCP address",
    copy: "Copy",
    copyUrl: "Copy the address",
    copySnippet: "Copy the snippet",
    copied: "Copied.",
    open: "No token needed here. This address only answers on this PC, while Replay Studio is running.",
    createTitle: "Create a token",
    createHint: "The assistant sends it with every request. You can revoke it at any time.",
    nameExample: "AI coach",
    manage: "Revoke tokens in Devices",
    createElsewhere: (page: ReactNode) => (
      <>A token is needed. Create it from a browser on the server: open {page}.</>
    ),
    setupTitle: "Set up your assistant",
    clients: "Assistant",
    claude: "Claude Code",
    claudeIntro: "Run this command in a terminal:",
    hermes: "Hermes",
    hermesIntro: "Add this to ~/.hermes/config.yaml:",
    antigravity: "Antigravity",
    antigravityIntro: "Add this to ~/.gemini/config/mcp_config.json:",
    other: "Cursor and others",
    otherIntro: "Add this to the MCP settings of your client, for example .cursor/mcp.json:",
    tokenPlaceholder: "<token>",
    replaceToken: "Replace <token> with your token.",
    ask: "Then ask your assistant, for example “Analyse my last replay”.",
  },
  agent: {
    title: "Review model",
    hint: "An OpenAI-compatible API that accepts images (base URL, model, key).",
    url: "API address",
    urlExample: "https://api.openai.com/v1",
    model: "Model",
    modelExample: "gpt-4o",
    token: "API key",
    tokenStored: "A key is stored. Leave empty to keep it.",
    tokenNone: "Optional",
    save: "Save",
    saving: "Saving",
    remove: "Remove",
    removing: "Removing",
    saved: "Review model saved.",
    removed: "Review model removed.",
    invalid: "Enter an http:// or https:// address and a model.",
    forbidden: "Only a person signed in to the web UI can change this.",
  },
  analysis: {
    button: "Analyse with the review model",
    running: "Analysis in progress…",
    done: "The review is saved.",
    failed: (reason: string, item: Item) =>
      `The model could not review this ${item.one}: ${reason}`,
    cost: (sent: string, received: string) => `${sent} tokens sent, ${received} received.`,
    noAgent: "No review model is set up. Add one on the AI assistant page.",
    forbidden: "Only a person signed in to the web UI can start an analysis.",
  },
  outcome: {
    dow4: { win: "Win", loss: "Loss", incomplete: "Incomplete" },
    wow: { win: "Timed", loss: "Depleted", incomplete: "Abandoned" },
    lol: { win: "Victory", loss: "Defeat", incomplete: "Incomplete" },
  },
  tone: { good: "Good", info: "Note", warn: "Warning", critical: "Critical" },
  importance: {
    legend: {
      dow4: { low: "Minor fight", medium: "Fight", high: "Major fight" },
      wow: { low: "Minor", medium: "Notable", high: "Major" },
      lol: { low: "Minor", medium: "Objective", high: "Major" },
    },
    spoken: { low: "low", medium: "medium", high: "high" },
    described: (label: string, range: string, level: string) =>
      `${label}, ${range}, ${level} importance`,
  },
  time: {
    range: (from: string, to: string) => `${from} to ${to}`,
  },
  list: {
    title: "Replays",
    result: "Result",
    allResults: "All results",
    results: {
      dow4: { win: "Wins", loss: "Losses", incomplete: "Unfinished" },
      wow: { win: "Timed", loss: "Depleted", incomplete: "Abandoned" },
      lol: { win: "Victories", loss: "Defeats", incomplete: "Unfinished" },
    },
    filteredEmpty: (item: Item) => `No ${item.one} with this result`,
    showAll: "Show every result",
    columns: {
      date: "Date",
      game: "Game",
      map: { dow4: "Map", wow: "Dungeon", lol: "Map" },
      level: "Level",
      players: "Players",
      outcome: "Result",
      duration: "Duration",
      fights: "Fights",
    },
    stats: {
      label: "Your record",
      record: { dow4: "Wins / losses", wow: "Timed / depleted", lol: "Wins / losses" },
      winRate: { dow4: "Win rate", wow: "Timed rate", lol: "Win rate" },
      averageDuration: "Average duration",
      topFaction: {
        dow4: "Most played",
        wow: "Most played class",
        lol: "Most played champion",
      },
      over: (count: number, item: Item) =>
        `Over ${String(count)} ${count === 1 ? item.one : item.other}`,
      played: (count: number, item: Item) =>
        `${String(count)} ${count === 1 ? item.one : item.other}`,
      baseline: {
        toggle: "Starting record",
        hint: (item: Item) =>
          `Enter your current in-game wins and losses. ${capitalise(item.other)} played afterwards are added automatically.`,
        wins: "In-game wins",
        losses: "In-game losses",
        save: "Save",
        reset: "Reset",
        saved: "Starting record saved.",
        cleared: "Starting record cleared.",
      },
    },
    empty: {
      title: (item: Item) => `No ${item.other} yet`,
      checkSettings: "Check the settings",
      dow4: {
        desktop: (item: Item) =>
          `Play a multiplayer ${item.one} of Dawn of War IV. Replay Studio uploads it when it ends, and its recording once the game is closed.`,
        withToken: (file: ReactNode, item: Item) => (
          <>
            Send the {file} of Dawn of War IV to the server with a device token. The server parses
            it and the {item.other} show up here.
          </>
        ),
        server: (file: ReactNode, item: Item) => (
          <>
            Send the {file} of Dawn of War IV to the server. The server parses it and the{" "}
            {item.other} show up here.
          </>
        ),
        where: (folder: ReactNode, item: Item) => (
          <>
            On Windows the log is in {folder}. The game overwrites it at each launch, so send it
            after the {item.one}.
          </>
        ),
      },
      wow: {
        desktop: (item: Item) =>
          `Run a Mythic+ ${item.one} of World of Warcraft with advanced combat logging on. Replay Studio reads the combat log and lists the ${item.other} here.`,
        withToken: (file: ReactNode, item: Item) => (
          <>
            Send the {file} of World of Warcraft to the server with a device token. The server
            parses it and the {item.other} show up here.
          </>
        ),
        server: (file: ReactNode, item: Item) => (
          <>
            Send the {file} of World of Warcraft to the server. The server parses it and the{" "}
            {item.other} show up here.
          </>
        ),
        where: (folder: ReactNode) => (
          <>On Windows the logs are in {folder}. Turn on advanced combat logging before the key.</>
        ),
      },
      lol: {
        desktop: (item: Item) =>
          `Play a League of Legends ${item.one}. Replay Studio polls Riot's Live Client Data while you play and uploads the ${item.one} when it ends.`,
        withToken: (file: ReactNode, item: Item) => (
          <>
            Send a League of Legends {file} snapshot to the server with a device token. The server
            parses it and the {item.other} show up here.
          </>
        ),
        server: (file: ReactNode, item: Item) => (
          <>
            Send a League of Legends {file} snapshot to the server. The server parses it and the{" "}
            {item.other} show up here.
          </>
        ),
        where: (folder: ReactNode) => (
          <>During a live game, Riot exposes the local API at {folder}.</>
        ),
      },
    },
  },
  match: {
    back: "All replays",
    unknownMap: { dow4: "Unknown map", wow: "Unknown dungeon", lol: "Unknown map" },
    notFoundTitle: (item: Item) => `${capitalise(item.one)} not found`,
    notFound: (item: Item) =>
      `This ${item.one} is not on the server. It may have been removed, or the link is wrong.`,
    game: "Game",
    mode: "Mode",
    date: "Date",
    duration: "Duration",
    team: (team: string) => `Team ${team}`,
    scoreboard: "Scoreboard",
  },
  key: {
    group: "Group",
    level: "Key level",
    time: "Time",
    midKeyTitle: "The log starts in the middle of the key",
    midKey:
      "The game was already logging a key in progress. The bosses and the time before that point are not in this log.",
    unnamedDungeon: "Unknown dungeon",
  },
  progression: {
    tiers: "Tiers",
    tier: (tier: string) => `Tier ${tier}`,
    noTier: "No tier reached.",
    milestones: "Build milestones",
    noMilestone: "No production or research building finished.",
    production: (n: string) => `Production ${n}`,
    chapelBarracks: "Chapel Barracks",
    armoury: "Armoury",
    sanctum: "Sanctum",
    researchcenter: "Research center",
  },
  recording: {
    region: "Recording",
    none: "No recording yet",
    noneHint: (item: Item) =>
      `The video of this ${item.one} will play here once a recording is uploaded.`,
    unplayableTitle: "The video does not play",
    unplayable:
      "The server knows this recording but could not send its file. It may have been moved or deleted on the server.",
    stage: { raw: "raw", cut: "cut", compressed: "compressed", copied: "copied" },
    raw: "Processing the recording: converting to MP4. It plays as uploaded meanwhile, if your browser reads that format.",
    cut: "Processing the recording: compressing. It already plays.",
    failed: (kept: string, reason: string) =>
      `Processing stopped, playing the ${kept} file: ${reason}`,
    fullscreen: "Fullscreen",
    keys: {
      title: "Keyboard shortcuts",
      list: [
        ["Space", "Play or pause"],
        ["← →", "5 s back or forward"],
        ["N P", "Next or previous chapter"],
      ] as readonly (readonly [string, string])[],
    },
    drawings: (titles: string) => `Drawings: ${titles}`,
  },
  minimap: {
    calibrate: "Calibrate the minimap",
    region: "Minimap calibration",
    help: "Frame the game's minimap: move the box, drag its corner to resize it. The coach's minimap frames use this crop. Do it again after changing the HUD Scale or the resolution.",
    box: "Minimap box",
    handle: "Resize the minimap box",
    save: "Save",
    reset: "Reset to default",
    cancel: "Cancel",
    saved: "Minimap saved",
    resetDone: "Minimap back to the default crop",
    colours: {
      legend: "Team colours",
      help: "Fix the team colours in the game's options and copy their hex codes here once, for every format. Replay Studio uses the ones the format needs: with one ally and two enemies, Ally 1 and Enemy 1 and 2. Leave all six empty to say nothing.",
      placeholder: "#rrggbb",
      you: "You",
      ally1: "Ally 1",
      ally2: "Ally 2",
      enemy1: "Enemy 1",
      enemy2: "Enemy 2",
      enemy3: "Enemy 3",
      swatch: (side: string) => `${side}: pick a colour`,
      invalid: "A hex code is six digits from 0 to 9 and A to F, like FF2FD6.",
      missing: "Fill in the six colours, or empty them all.",
      clear: "Clear colours",
      cleared: "Team colours cleared",
    },
  },
  attach: {
    action: "Attach a video",
    suggested: (folder: ReactNode, item: Item) => (
      <>
        A video fits this {item.one} in {folder}. Attach it?
      </>
    ),
    accept: "Attach",
    ignore: "Ignore",
    queued: "Video queued. It uploads once the game is closed.",
    replace: "Replace the video",
    replaceConfirm: "The current video is deleted once the new one is uploaded.",
    replacePick: "Pick the new video",
    cancel: "Cancel",
  },
  timeline: {
    label: (item: Item) => `${capitalise(item.one)} timeline`,
    chapters: "Coaching chapters",
    chaptersRow: "Chapters",
    fights: { dow4: "Fights", wow: "Bosses", lol: "Highlights" },
    findings: "Findings",
    play: (label: string, from: string) => `Play ${label} from ${from}`,
    pinned: "Pinned",
  },
  pins: {
    pinMatch: (item: Item) => `Pin the ${item.one}`,
    unpinMatch: (item: Item) => `Unpin the ${item.one}`,
    matchPinned: (item: Item) => `${capitalise(item.one)} pinned. Retention keeps all of it.`,
    matchUnpinned: (item: Item) => `${capitalise(item.one)} unpinned.`,
    pinMoment: "Pin this moment",
    momentPinned: (range: string) => `Pinned ${range}. Retention keeps it.`,
    unpin: (range: string) => `Unpin ${range}`,
    unpinned: (range: string) => `Unpinned ${range}.`,
    list: "Pinned moments",
    hint: "Pinned moments are never thinned or deleted.",
  },
  thinning: {
    thinned:
      "Retention kept only the important fights and your pinned moments. Playback skips the rest.",
    droppedTitle: "Recording removed",
    dropped:
      "Retention removed this recording as it aged. The log stays, with a frame of each fight.",
    shots: "Removed fights",
    shot: (at: string) => `Frame at ${at}`,
  },
  storage: {
    hint: "Recordings get smaller as they age. Pinned moments and logs are never deleted.",
    usage: "Used",
    uploaded: "Uploaded",
    kept: "Kept now",
    savedBytes: "Saved",
    savedShare: (share: string) => `${share} of the upload`,
    ofQuota: (quota: ReactNode) => <>of {quota}</>,
    retention: "Retention",
    fullDays: "Whole video for",
    fullDaysHint: "Days after the upload.",
    spansImportance: "Then keep",
    spansDays: "Until",
    spansDaysHint: "Not shorter than the whole video.",
    lateImportance: "After that",
    keep: {
      high: "Major fights only",
      medium: "All fights but skirmishes",
      low: "All fights, skirmishes included",
      pins: "Pinned moments only",
    } as Record<"high" | "medium" | "low" | "pins", string>,
    quotaLabel: "Disk quota in GB",
    quotaHint:
      "Empty for none. Once it is exceeded, the oldest unpinned recordings are thinned first, then removed.",
    invalid: {
      days: "Delays are whole numbers of days.",
      order: "The second delay must not be shorter than the first.",
      quota: "The quota is a positive number of GB, or empty for none.",
    },
    globalTitle: "All games",
    globalHint:
      "One quota for the folders of every game together: recordings, frames and logs. The database is not counted.",
    globalQuotaLabel: "Disk quota for all games in GB",
    globalQuotaHint:
      "Empty for none. Once it is exceeded, the oldest unpinned recordings of any game are thinned first, then removed.",
    globalOverQuota:
      "Over the global quota even after the next pass. What is left is pinned, recent or a log, so nothing more is deleted.",
    globalSaved: "Storage settings saved for all games.",
    saveGlobal: "Save quota",
    save: "Save",
    saving: "Saving",
    saved: (game: string) => `Storage settings saved for ${game}.`,
    next: "Next pass",
    nextFrees: (size: ReactNode) => <>Next pass: frees {size}</>,
    nothing: "Nothing to free.",
    overQuota:
      "Over the quota even after the next pass. What is left is pinned, recent or a log, so nothing more is deleted.",
    action: { thin: "Thin", drop: "Remove" },
    reason: (rule: "age" | "quota" | "global_quota", days: number) =>
      rule === "age"
        ? `${String(days)} days old`
        : rule === "quota"
          ? "over the quota"
          : "over the global quota",
    match: (id: string, item: Item) => `${capitalise(item.one)} ${id}`,
  },
  media: {
    title: "Media",
    hint: "The recordings this server receives, what it does with them, and the disk they take.",
    tabs: "Media views",
    receptions: "Receptions",
    processing: "Processing",
    storage: "Storage",
    noReceptions: "No upload over the last 7 days",
    noReceptionsHint: "A recording shows here as soon as a PC starts sending it.",
    from: (device: string) => `From ${device}`,
    unknownDevice: "From a browser or the server token",
    received: "Received",
    rate: "Rate",
    lastChunk: "Last chunk",
    noChunk: "None yet",
    finished: "Finished",
    state: {
      receiving: "Receiving",
      stalled: "Stalled",
      complete: "Complete",
      failed: "Failed",
    },
    stalled:
      "No chunk for 2 minutes or more. The PC may be off, asleep or in a game, and resumes where it stopped.",
    progress: (match: string) => `Upload of ${match}`,
    waitingForGame: "The game is running on this PC. Processing resumes once it closes.",
    running: "Running now",
    queue: "Queue",
    noProcessing: "Nothing to process",
    noProcessingHint: "Each new recording is cut, then compressed if it needs it.",
    step: { cut: "Cut", compress: "Compress", thin: "Thin", drop: "Remove" },
    stepOf: (step: string, match: string) => `${step} of ${match}`,
    started: "Started",
    queued: "Queued",
    stepFailed: (reason: string) => `Failed, runs again when the server restarts: ${reason}`,
  },
  uploads: {
    title: "Uploads",
    hint: "The recordings this PC sends to the server. They upload once the game is closed.",
    pause: "Pause all",
    resume: "Resume all",
    paused: "Uploads paused. The chunk in flight finishes first.",
    pausedToast: "Uploads paused.",
    resumedToast: "Uploads resumed.",
    emptyTitle: "Nothing to upload",
    empty: "A recording queues here as soon as one is ready.",
    state: {
      waiting_for_game: "Waits for the game to close",
      queued: "Queued",
      uploading: "Uploading",
      paused: "Paused",
      failed: "Failed",
      done: "Uploaded",
    },
    sent: "Sent",
    rate: "Rate",
    eta: "Time left",
    file: "File",
    progress: (file: string) => `Upload of ${file}`,
    failed: (reason: string) => `Failed, retrying on its own: ${reason}`,
    retry: "Retry now",
    retried: "Retrying.",
    remove: "Remove",
    removeNamed: (file: string) => `Remove ${file}`,
    removeConfirm: (file: string) =>
      `Remove ${file} from the uploads? The server will not get it. The video stays on this PC.`,
    removeYes: "Remove from the uploads",
    cancel: "Cancel",
    removed: (file: string) => `${file} removed from the uploads.`,
    see: "See the uploads",
    line: {
      uploading: (n: number, total: number, bytes: string, eta: string | null) =>
        `Upload ${String(n)}/${String(total)} — ${bytes}${eta === null ? "" : ` — ${eta}`}`,
      paused: (waiting: number) => `Uploads paused — ${String(waiting)} waiting`,
      waiting: (waiting: number) =>
        waiting === 1
          ? "1 upload waits for the game to close"
          : `${String(waiting)} uploads wait for the game to close`,
    },
  },
  coaching: {
    title: "Coaching",
    saved: (date: string) => `Review saved ${date}`,
    noneTitle: "No review yet",
    none: (item: Item) =>
      `Ask your coaching agent for one. It reads this ${item.one} from Replay Studio and saves its review here. Copy this request and paste it to the agent:`,
    request: (game: string, id: string, item: Item) =>
      `Review the ${game} ${item.one} ${id} in Replay Studio and save your coaching.`,
    copyRequest: "Copy the request",
    copied: "Request copied. Paste it to your agent.",
    copyFailed: "Copy failed. Select the request and copy it by hand.",
    developers: "For developers",
    api: (tool: ReactNode, route: ReactNode) => (
      <>
        An agent saves a review over MCP with {tool}. A script can send it with {route}.
      </>
    ),
    tabs: "Review parts",
    chapters: "Chapters",
    diagrams: "Diagrams",
    history: "History",
    noChapters: "This review has no timed chapters.",
    noDiagrams: "This review has no diagram.",
    noHistory: "No earlier review.",
    diagram: {
      you: "You",
      ally: "Ally",
      enemy: "Enemy",
      move: "Move",
      retreat: "Retreat",
      attack: "Attack",
      legend: "Legend",
      locator: "Part of the map shown",
      frame: (at: string) => `Video frame at ${at}`,
      watch: (at: string) => `Play the video from ${at}`,
      summary: (title: string, groups: string, arrows: number, zones: number) =>
        `${title}. Map with ${String(zones)} ${zones === 1 ? "zone" : "zones"}, ${String(arrows)} ${arrows === 1 ? "arrow" : "arrows"}. Groups: ${groups}.`,
      groupOf: (label: string, side: string) => `${label} (${side})`,
    },
  },
  desktop: {
    welcome: "Welcome to Replay Studio",
    welcomeHint: "Five questions, then Replay Studio records and uploads your replays on its own.",
    steps: {
      games: "Games",
      server: "Server",
      recording: "Recording",
      log: "Game log",
      startup: "Start-up",
    },
    progress: "Setup steps",
    stepOf: (step: number, total: number, name: string) =>
      `Step ${String(step)} of ${String(total)}: ${name}`,
    settingsUnreadable: (error: string) =>
      `The saved settings could not be read and will be replaced: ${error}`,
    back: "Back",
    next: "Next",
    finish: "Finish",
    starting: "Starting",
    settingsTitle: "Settings",
    version: (version: string) => `Replay Studio ${version}`,
    failed: {
      log_upload: "Uploading the game log failed",
      recorder: "Recording failed",
      queue: "Uploading a recording failed",
    },
    retrying: (what: string, error: ReactNode) => (
      <>
        {what}, retrying on its own: {error}
      </>
    ),
    save: "Save",
    saving: "Saving",
    saved: "Saved.",
    display: "Display",
    languageHint: "Maps and factions keep the names the game shows.",
  },
  mode: {
    title: "Where should your replays live?",
    local: "On this PC",
    localHint: "Everything runs here. Best for a single player.",
    remote: "On my home server",
    remoteHint: "This PC records and uploads. The Replay Studio server keeps the replays.",
    address: "Server address",
    addressExample: "http://homeserver:17420",
    signIn: "Log in to the server",
    signInHint: "Replay Studio asks the server for a token for this PC. Your password is not kept.",
    device: "Name of this PC",
    deviceExample: "Gaming PC",
    deviceHint: "How this PC shows in the device list of the server.",
    connect: "Connect",
    connected: "This PC is connected to the server.",
    connecting: "Connecting",
    advanced: "Advanced",
    advancedHint: "Paste a device token instead of logging in.",
    token: "Device token",
    tokenNone: "rs_…",
    tokenSaved: "Saved. Type to replace it.",
    tokenHint: "The token is kept in Windows Credential Manager, never in a file.",
    tokenEnvironment: "REPLAY_STUDIO_TOKEN is set on this PC and overrides it.",
    environment: (command: ReactNode) => (
      <>
        This PC uses the REPLAY_STUDIO_TOKEN environment variable, not a token from “Connect”. To
        connect from here, remove it in PowerShell with {command}, then quit Replay Studio from the
        tray and start it again.
      </>
    ),
    test: "Test connection",
    testing: "Testing",
    waiting: "Waiting for the server. A home server that sleeps can take up to 2 minutes to wake.",
  },
  pairing: {
    paired: (device: string) => `Connected. This PC is “${device}” on the server.`,
    wrong: "Wrong username or password.",
    refused: (error: string) => `The server refused: ${error}`,
    environment:
      "No token was created: this PC uses the REPLAY_STUDIO_TOKEN environment variable, which would go before it. Remove the variable, then restart Replay Studio.",
  },
  verdict: {
    ok: "Connected. The server accepts the token.",
    unauthorized: "The server refused the token. Connect again with your username and password.",
    unreachable: (reason: string) =>
      `Nothing answers at this address. Check the address and that the server is on. (${reason})`,
    timeout: (seconds: number) =>
      `The server did not answer within ${String(seconds)} seconds. If it sleeps when unused, it may still be starting: test again in a minute.`,
    notReplayStudio: (status: number) =>
      `Something answers at this address, but it is not a Replay Studio server (HTTP ${String(status)}). Check the port and the path.`,
  },
  nvidia: {
    title: "Recording with NVIDIA App",
    record: "Record my PvP sessions",
    looking: "Looking for NVIDIA App",
    ready: "NVIDIA App is ready to record.",
    silent: "NVIDIA App does not answer.",
    silentHint: "Replay Studio starts and stops its recording for you. Turn this on once:",
    howTo: [
      "Open NVIDIA App and its Settings.",
      "Under Features, turn on the In-Game Overlay.",
      "Turn on MCP server access.",
    ],
    withoutIt: "Without it, replays are still uploaded, without video.",
    checkAgain: "Check again",
    gallery: "Folder where NVIDIA App saves recordings",
    missed: (folder: ReactNode) => (
      <>No video of the last replay was found in {folder}. Check the folder NVIDIA App saves to.</>
    ),
    browse: "Browse",
  },
  games: {
    title: "Your games",
    hint: "Replay Studio only watches the games you pick on this PC. You can change them in the settings, and a game you turn off keeps its replays.",
    about: {
      dow4: "Reads Player.log and records your PvP sessions.",
      wow: "Mythic+ runs, read from the combat log.",
      lol: "Reads Riot's local Live Client Data API while you play.",
    },
  },
  log: {
    dow4: {
      title: "Dawn of War IV log",
      hint: "Replay Studio reads the replays from the log the game writes. Nothing touches the game.",
      label: "Player.log",
      found: "Found the game log.",
      missing:
        "No log there yet. The game writes it at its first launch, so this is fine on a new PC.",
    },
    wow: {
      title: "World of Warcraft logs",
      hint: "Replay Studio reads your Mythic+ runs from the logs the game writes in its Logs folder. Nothing touches the game.",
      label: "Logs folder",
      found: "Found the Logs folder.",
      missing:
        "No Logs folder found. Choose the Logs folder of your World of Warcraft install, usually _retail_\\Logs.",
    },
    lol: {
      title: "League of Legends Live Client Data",
      hint: "Replay Studio polls Riot's local Live Client Data API during your game. No folder or log file is required.",
      label: "Live Client Data",
      found: "No local log folder needed — polling starts automatically when a game opens.",
      missing: "No local log folder needed.",
    },
  },
  lol: {
    title: "Performance breakdown",
    kda: "KDA",
    kdaRatio: (ratio: string) => `${ratio} ratio`,
    kp: (share: string) => `${share} KP`,
    cs: "CS",
    csPerMin: (rate: string) => `${rate} / min`,
    csBenchmarks: "CS checkpoints",
    csAt10: "CS@10",
    csAt15: "CS@15",
    csAt20: "CS@20",
    wardScore: "Ward score",
    phaseDeaths: "Deaths by phase",
    phaseDeathsHint: "Early / Mid / Late",
    objectives: "Objectives",
    dragons: "Dragons",
    heralds: "Herald",
    grubs: "Grubs",
    barons: "Baron",
    turrets: "Turrets",
    itemTimings: "Item timings",
    noItems: "No completed items recorded.",
  },
  startup: {
    title: "Start with Windows",
    launch: "Launch Replay Studio when I log in",
    launchHint: "It waits in the tray and records as soon as a game starts.",
  },
  problem: {
    games: "Pick at least one game.",
    server_url: "Enter the server address, like http://homeserver:17420.",
    sign_in: "Connect to the server first, or paste a device token under Advanced.",
    gallery: "Choose the folder where NVIDIA App saves recordings.",
    player_log: "Choose the Dawn of War IV Player.log.",
    wow_logs: "Choose the World of Warcraft Logs folder.",
  },
};

export type Messages = typeof en;
