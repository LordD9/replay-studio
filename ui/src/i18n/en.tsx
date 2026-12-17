import type { ReactNode } from "react";

/** The source language. `fr.tsx` must give every key the same shape, or `tsc` fails. */
export const en = {
  app: {
    name: "Replay Studio",
    nav: "Main",
    matches: "Matches",
    settings: "Settings",
    language: "Language",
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
  },
  notFound: {
    title: "Page not found",
    body: "This page does not exist, or it moved.",
    action: "All matches",
  },
  auth: {
    title: "Access token needed",
    body: (variable: ReactNode) => (
      <>
        This server asks for a token. It is the value of {variable} on the server. It stays in this
        browser.
      </>
    ),
    refused: "The server refused the saved token. Enter it again.",
    token: "Token",
    save: "Save token",
    desktopTitle: "Access refused",
    desktopRefused: "The server refused the token.",
    desktopFix: "Change it in the settings.",
  },
  outcome: { win: "Win", loss: "Loss", incomplete: "Incomplete" },
  tone: { good: "Good", info: "Note", warn: "Warning", critical: "Critical" },
  importance: {
    low: "Minor fight",
    medium: "Fight",
    high: "Major fight",
    spoken: { low: "low", medium: "medium", high: "high" },
    described: (label: string, range: string, level: string) =>
      `${label}, ${range}, ${level} importance`,
  },
  time: {
    range: (from: string, to: string) => `${from} to ${to}`,
  },
  list: {
    title: "Matches",
    game: "Game",
    allGames: "All games",
    columns: {
      date: "Date",
      game: "Game",
      map: "Map",
      mode: "Mode",
      players: "Players",
      outcome: "Result",
      duration: "Duration",
      fights: "Fights",
    },
    stats: {
      label: "Your record",
      record: "Wins / losses",
      winRate: "Win rate",
      averageDuration: "Average duration",
      topFaction: "Most played",
      over: (count: number) => (count === 1 ? "Over 1 match" : `Over ${String(count)} matches`),
      played: (count: number) => (count === 1 ? "1 match" : `${String(count)} matches`),
    },
    empty: {
      title: "No matches yet",
      desktop:
        "Play a multiplayer match of Dawn of War IV. Replay Studio uploads it when it ends, and its recording once the game is closed.",
      server: (file: ReactNode) => (
        <>
          Send the {file} of Dawn of War IV to the server. The server parses it and the matches show
          up here.
        </>
      ),
      where: (folder: ReactNode) => (
        <>
          On Windows the log is in {folder}. The game overwrites it at each launch, so send it after
          the match.
        </>
      ),
    },
  },
  match: {
    back: "All matches",
    unknownMap: "Unknown map",
    unknown: "Unknown game or match.",
    game: "Game",
    mode: "Mode",
    date: "Date",
    duration: "Duration",
    team: (team: string) => `Team ${team}`,
    scoreboard: "Scoreboard",
  },
  recording: {
    region: "Recording",
    none: "No recording yet.",
    noneHint: "The video of this match will play here once a recording is uploaded.",
    stage: { raw: "raw", cut: "cut", compressed: "compressed", copied: "copied" },
    raw: "Processing the recording: converting to MP4. It plays as uploaded meanwhile, if your browser reads that format.",
    cut: "Processing the recording: compressing. It already plays.",
    failed: (kept: string, reason: string) =>
      `Processing stopped, playing the ${kept} file: ${reason}`,
    fullscreen: "Fullscreen",
    keys: "Space play or pause, arrows 5 s back or forward, N and P next or previous chapter.",
    chapterPlaying: "Chapter playing",
    drawings: (titles: string) => `Drawings: ${titles}`,
  },
  timeline: {
    label: "Match timeline",
    chapters: "Coaching chapters",
    fights: "Fights",
    play: (label: string, from: string) => `Play ${label} from ${from}`,
  },
  coaching: {
    title: "Coaching",
    saved: (date: string) => `Review saved ${date}`,
    noneTitle: "No review yet",
    none: (tool: ReactNode, route: ReactNode) => (
      <>
        An agent saves one over MCP with {tool}, or with {route}.
      </>
    ),
    tabs: "Review parts",
    chapters: "Chapters",
    diagrams: "Diagrams",
    history: "History",
    noChapters: "This review has no timed chapters.",
    noDiagrams: "This review has no diagram.",
    noHistory: "No earlier review.",
  },
  desktop: {
    welcome: "Welcome to Replay Studio",
    welcomeHint: "Four questions, then Replay Studio records and uploads your matches on its own.",
    steps: { server: "Server", recording: "Recording", log: "Game log", startup: "Start-up" },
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
    save: "Save",
    saving: "Saving",
    saved: "Saved.",
    display: "Display",
    languageHint: "Matches, maps and factions keep the names the game shows.",
  },
  mode: {
    title: "Where should your matches live?",
    local: "On this PC",
    localHint: "Everything runs here. Best for a single player.",
    remote: "On my home server",
    remoteHint: "This PC records and uploads. The Replay Studio server keeps the matches.",
    address: "Server address",
    addressExample: "http://homeserver:17420",
    token: "Token",
    tokenNone: "REPLAY_STUDIO_TOKEN of the server",
    tokenSaved: "Saved. Type to replace it.",
    tokenHint: "The token is kept in Windows Credential Manager, never in a file.",
    tokenEnvironment: "REPLAY_STUDIO_TOKEN is set on this PC and overrides it.",
    test: "Test connection",
    testing: "Testing",
    waiting: "Waiting for the server. A home server that sleeps can take up to 2 minutes to wake.",
  },
  verdict: {
    ok: "Connected. The server accepts the token.",
    unauthorized: "The server refused the token. Copy REPLAY_STUDIO_TOKEN from the server again.",
    unreachable: (reason: string) =>
      `Nothing answers at this address. Check the address and that the server is on. (${reason})`,
    timeout: (seconds: number) =>
      `The server did not answer within ${String(seconds)} seconds. If it sleeps when unused, it may still be starting: test again in a minute.`,
    notReplayStudio: (status: number) =>
      `Something answers at this address, but it is not a Replay Studio server (HTTP ${String(status)}). Check the port and the path.`,
  },
  nvidia: {
    title: "Recording with NVIDIA App",
    record: "Record my PvP matches",
    looking: "Looking for NVIDIA App",
    ready: "NVIDIA App is ready to record.",
    silent: "NVIDIA App does not answer.",
    silentHint: "Replay Studio starts and stops its recording for you. Turn this on once:",
    howTo: [
      "Open NVIDIA App and its Settings.",
      "Under Features, turn on the In-Game Overlay.",
      "Turn on MCP server access.",
    ],
    withoutIt: "Without it, matches are still uploaded, without video.",
    checkAgain: "Check again",
    gallery: "Folder where NVIDIA App saves recordings",
    browse: "Browse",
  },
  log: {
    title: "Dawn of War IV log",
    hint: "Replay Studio reads the matches from the log the game writes. Nothing touches the game.",
    label: "Player.log",
    found: "Found the game log.",
    missing:
      "No log there yet. The game writes it at its first launch, so this is fine on a new PC.",
  },
  startup: {
    title: "Start with Windows",
    launch: "Launch Replay Studio when I log in",
    launchHint: "It waits in the tray and records when a match starts.",
  },
  problem: {
    server_url: "Enter the server address, like http://homeserver:17420.",
    gallery: "Choose the folder where NVIDIA App saves recordings.",
    player_log: "Choose the Dawn of War IV Player.log.",
  },
};

export type Messages = typeof en;
