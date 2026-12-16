import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import http from 'node:http';
import crypto from 'node:crypto';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { StdioServerTransport } from '@modelcontextprotocol/sdk/server/stdio.js';
import { z } from 'zod';
import {
  loadAllTelemetrySessions,
  parseVideoStartMs,
  formatTime,
  getDefaultPlayerLogPath,
} from './telemetry.mjs';
import {
  findFfmpegBins,
  probeVideo,
  extractFrame,
  extractClip,
  generateHudSheets,
} from './media.mjs';
import { detectOutcomeFromVideo } from './ocr.mjs';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const PLUGIN_ROOT = path.resolve(__dirname, '..');
const UI_HTML_PATH = path.join(PLUGIN_ROOT, 'ui', 'dist', 'studio.html');
const APP_URI = 'ui://dow4-replay-studio/app.html';
const APP_MIME = 'text/html;profile=mcp-app';

// --- CLI args ---
const argv = process.argv.slice(2);
const WEB_ONLY = argv.includes('--web') || argv.includes('--web-only');
const argVal = (prefix, fallback) => {
  const hit = argv.find((a) => a.startsWith(prefix));
  return hit ? hit.slice(prefix.length) : fallback;
};

const DATA_DIR = argVal('--data-dir=', path.join(os.homedir(), '.dow4-replay-studio'));
const PREFERRED_PORT = Number(argVal('--port=', process.env.DOW4_STUDIO_PORT || '17420'));

fs.mkdirSync(DATA_DIR, { recursive: true });
fs.mkdirSync(path.join(DATA_DIR, 'coaching'), { recursive: true });
fs.mkdirSync(path.join(DATA_DIR, 'artifacts'), { recursive: true });
fs.mkdirSync(path.join(DATA_DIR, 'telemetry'), { recursive: true });

const CONFIG_PATH = path.join(DATA_DIR, 'config.json');
const OVERRIDES_PATH = path.join(DATA_DIR, 'overrides.json');

function loadOverrides() {
  if (!fs.existsSync(OVERRIDES_PATH)) return {};
  try {
    return JSON.parse(fs.readFileSync(OVERRIDES_PATH, 'utf8')) || {};
  } catch {
    return {};
  }
}

function saveOutcomeOverride(replayId, patch) {
  const all = loadOverrides();
  const prev = all[replayId] || {};
  const next = { ...prev, ...patch, updatedAt: new Date().toISOString() };
  if (next.outcome === 'unknown' || next.outcome === null || next.outcome === '') {
    delete next.outcome;
  }
  if (!next.outcome && !next.matchConfig && !next.mapName && !next.ocrScanned) {
    delete all[replayId];
  } else {
    all[replayId] = next;
  }
  fs.writeFileSync(OVERRIDES_PATH, JSON.stringify(all, null, 2), 'utf8');
  return all[replayId] || null;
}

const ocrScanState = {
  running: false,
  done: 0,
  total: 0,
  foundWins: 0,
  foundLosses: 0,
};

function startBackgroundOutcomeScan(forceRescan = false) {
  if (ocrScanState.running) return ocrScanState;
  const cat = buildCatalog();
  const overrides = loadOverrides();
  const queue = cat.matches.filter((m) => {
    if (m.source !== 'video-only' || !m.video?.path) return false;
    const ov = overrides[m.id] || {};
    if (forceRescan) return m.outcome === 'unknown' || ov.ocrSource === 'auto';
    return m.outcome === 'unknown' && !ov.ocrScanned;
  });
  if (!queue.length) return ocrScanState;

  ocrScanState.running = true;
  ocrScanState.done = 0;
  ocrScanState.total = queue.length;
  ocrScanState.foundWins = 0;
  ocrScanState.foundLosses = 0;
  broadcastEvent('ocr_progress', { ...ocrScanState });

  (async () => {
    for (const m of queue) {
      try {
        const res = await detectOutcomeFromVideo(m.video.path);
        const patch = { ocrScanned: true, ocrSource: 'auto' };
        if (res.outcome === 'win' || res.outcome === 'loss') {
          patch.outcome = res.outcome;
          if (res.outcome === 'win') ocrScanState.foundWins++;
          else ocrScanState.foundLosses++;
        }
        saveOutcomeOverride(m.id, patch);
      } catch {
        saveOutcomeOverride(m.id, { ocrScanned: true, ocrSource: 'auto' });
      }
      ocrScanState.done++;
      broadcastEvent('ocr_progress', { ...ocrScanState });
      if (ocrScanState.done % 3 === 0 || ocrScanState.done === ocrScanState.total) {
        broadcastEvent('catalog_updated', { reason: 'ocr' });
      }
    }
    ocrScanState.running = false;
    broadcastEvent('ocr_progress', { ...ocrScanState });
    broadcastEvent('catalog_updated', { reason: 'ocr_done' });
  })();

  return ocrScanState;
}

function defaultVideoDirs() {
  const home = os.homedir();
  const candidates =
    process.platform === 'win32'
      ? [
          'D:\\DoW4Videos',
          path.join(home, 'Videos', 'NVIDIA'),
          path.join(home, 'Videos', 'Captures'),
          path.join(home, 'Videos'),
          'G:\\My Drive\\DoW4\\Videos',
          'G:\\Mon Drive\\DoW4\\Videos',
        ]
      : process.platform === 'darwin'
      ? [path.join(home, 'Movies'), path.join(home, 'Desktop')]
      : [
          path.join(home, 'Videos'),
          path.join(home, 'Vidéos'),
          path.join(home, 'Videos', 'OBS'),
          path.join(home, 'Videos', 'gpu-screen-recorder'),
          path.join(home, 'Videos', 'ReplaySorcery'),
        ];
  return candidates.filter((d) => fs.existsSync(d));
}

function loadConfig() {
  let cfg = {
    videoDirs: defaultVideoDirs(),
    playerLogPath: getDefaultPlayerLogPath(),
    extraTelemetryDirs: [
      path.join(DATA_DIR, 'telemetry'),
      path.join(os.homedir(), '.gemini', 'antigravity', 'scratch', 'dow4-coach', 'telemetry'),
    ].filter((d) => fs.existsSync(d)),
    defaultVideoOffset_s: 72,
  };
  if (fs.existsSync(CONFIG_PATH)) {
    try {
      const saved = JSON.parse(fs.readFileSync(CONFIG_PATH, 'utf8'));
      cfg = { ...cfg, ...saved };
    } catch {
      // keep defaults
    }
  }
  return cfg;
}

function saveConfig(next) {
  const cur = loadConfig();
  const merged = {
    ...cur,
    ...(Array.isArray(next.videoDirs) ? { videoDirs: next.videoDirs.filter(Boolean) } : {}),
    ...(typeof next.playerLogPath === 'string' && next.playerLogPath ? { playerLogPath: next.playerLogPath } : {}),
    ...(Array.isArray(next.extraTelemetryDirs) ? { extraTelemetryDirs: next.extraTelemetryDirs.filter(Boolean) } : {}),
    ...(typeof next.defaultVideoOffset_s === 'number' ? { defaultVideoOffset_s: next.defaultVideoOffset_s } : {}),
    ...(next.coachConversationId !== undefined ? { coachConversationId: next.coachConversationId } : {}),
    ...(next.careerBaseline !== undefined ? { careerBaseline: next.careerBaseline } : {}),
  };
  fs.writeFileSync(CONFIG_PATH, JSON.stringify(merged, null, 2), 'utf8');
  return merged;
}

function walkVideos(dir, out = [], depth = 3) {
  if (!dir || depth < 0 || !fs.existsSync(dir)) return out;
  let entries;
  try {
    entries = fs.readdirSync(dir, { withFileTypes: true });
  } catch {
    return out;
  }
  for (const e of entries) {
    const full = path.join(dir, e.name);
    if (e.isDirectory() && depth > 0) {
      walkVideos(full, out, depth - 1);
    } else if (e.isFile() && /\.(mp4|mkv|mov)$/i.test(e.name)) {
      if (!/dawn\s*of\s*war|dow4/i.test(e.name) && !/dow4/i.test(full)) continue;
      try {
        const st = fs.statSync(full);
        if (st.size < 2 * 1024 * 1024) continue; // skip 0-byte active recordings
        const startMs = parseVideoStartMs(e.name, st.mtimeMs);
        out.push({
          path: full,
          name: e.name,
          size_mb: Math.round((st.size / (1024 * 1024)) * 10) / 10,
          size_bytes: st.size,
          startMs,
          mtimeMs: st.mtimeMs,
        });
      } catch {
        // skip inaccessible file
      }
    }
  }
  return out;
}

function stableId(str) {
  return crypto.createHash('sha1').update(str).digest('hex').slice(0, 12);
}

function coachingPath(replayId) {
  return path.join(DATA_DIR, 'coaching', `${replayId.replace(/[^a-zA-Z0-9_-]/g, '_')}.json`);
}

function loadCoaching(replayId) {
  const p = coachingPath(replayId);
  if (!fs.existsSync(p)) return null;
  try {
    return JSON.parse(fs.readFileSync(p, 'utf8'));
  } catch {
    return null;
  }
}

function saveCoaching(replayId, bundle) {
  const p = coachingPath(replayId);
  const payload = { ...bundle, replayId, updatedAt: new Date().toISOString() };
  fs.writeFileSync(p, JSON.stringify(payload, null, 2), 'utf8');
  return payload;
}

/**
 * Build unified LoL-style Match Catalog combining Player.log telemetry + local/Drive videos + saved coaching.
 */
function buildCatalog() {
  const cfg = loadConfig();
  const sessions = loadAllTelemetrySessions(DATA_DIR);

  // Deduplicate videos by filename (prefer local D:\ over G:\ if same file exists in both)
  const rawVideos = [];
  for (const d of cfg.videoDirs || []) walkVideos(d, rawVideos, 3);
  const byName = new Map();
  for (const v of rawVideos) {
    const prev = byName.get(v.name);
    if (!prev || (!v.path.startsWith('G:') && prev.path.startsWith('G:'))) {
      byName.set(v.name, v);
    }
  }
  const videos = [...byName.values()].sort((a, b) => b.startMs - a.startMs);
  const usedVideos = new Set();

  const matches = [];

  for (const s of sessions) {
    // Pair closest video within ±180 seconds of match start
    let bestVid = null;
    let bestDelta = 180_000;
    for (const v of videos) {
      if (usedVideos.has(v.name)) continue;
      const delta = Math.abs((v.startMs || 0) - (s.startedMs || 0));
      if (delta <= bestDelta) {
        bestDelta = delta;
        bestVid = v;
      }
    }
    if (bestVid) usedVideos.add(bestVid.name);

    const id = s.sessionId;
    const coaching = loadCoaching(id);
    const estVideoDur = bestVid ? Math.round((bestVid.mtimeMs - bestVid.startMs) / 1000) : 0;
    const videoOffset_s =
      bestVid && estVideoDur > s.duration_s + 20 && estVideoDur - s.duration_s < 240
        ? Math.max(0, Math.round(estVideoDur - s.duration_s - 12))
        : cfg.defaultVideoOffset_s ?? 72;

    matches.push({
      id,
      source: bestVid ? 'telemetry+video' : 'telemetry',
      startedMs: s.startedMs,
      startedAt: s.startedAt,
      mapName: s.mapName,
      scenarioId: s.scenarioId,
      matchConfig: s.matchConfig,
      gameMode: s.gameMode,
      version: s.version,
      outcome: s.outcome,
      duration_s: s.duration_s,
      localPlayer: s.localPlayer,
      players: s.players,
      allies: s.allies,
      enemies: s.enemies,
      economyType: s.economyType,
      kpis: s.kpis,
      autoFlags: s.autoFlags,
      fightsCount: s.fights.length,
      hasVideo: Boolean(bestVid),
      video: bestVid,
      videoOffset_s,
      hasCoaching: Boolean(coaching),
      coachingChaptersCount: coaching?.chapters?.length || 0,
      _telemetry: s,
    });
  }

  // Add older video-only replays (recorded before telemetry archiving)
  const overrides = loadOverrides();
  for (const v of videos) {
    if (usedVideos.has(v.name)) continue;
    const id = `vid_${stableId(v.name)}`;
    const ov = overrides[id] || {};
    if (ov.deleted) continue;
    const coaching = loadCoaching(id);
    const d = new Date(v.startMs);
    const estDur = Math.max(0, Math.round((v.mtimeMs - v.startMs) / 1000));
    matches.push({
      id,
      source: 'video-only',
      startedMs: v.startMs,
      startedAt: d.toLocaleString('fr-FR'),
      mapName: ov.mapName || v.name.replace(/^Warhammer\s+40000\s+Dawn\s+of\s+War\s+IV\s+/i, '').replace(/\.mp4$/i, ''),
      scenarioId: null,
      matchConfig: ov.matchConfig || 'Replay',
      gameMode: 'Vidéo seule',
      version: null,
      outcome: ov.outcome === 'win' || ov.outcome === 'loss' ? ov.outcome : 'unknown',
      outcomeManual: Boolean(ov.outcome === 'win' || ov.outcome === 'loss'),
      duration_s: estDur > 30 && estDur < 7200 ? estDur : 0,
      localPlayer: null,
      players: [],
      allies: [],
      enemies: [],
      economyType: 'necrons',
      kpis: null,
      autoFlags: [],
      fightsCount: 0,
      hasVideo: true,
      video: v,
      videoOffset_s: 0,
      hasCoaching: Boolean(coaching),
      coachingChaptersCount: coaching?.chapters?.length || 0,
      _telemetry: null,
    });
  }

  const filteredMatches = matches.filter((m) => !overrides[m.id]?.deleted);
  filteredMatches.sort((a, b) => (b.startedMs || 0) - (a.startedMs || 0));
  matches.length = 0;
  matches.push(...filteredMatches);

  // Compute LoL-style Profile Summary across matches with known outcome
  // If user configured their exact in-game careerBaseline (wins/losses at sinceMs), start from that and add all newer games!
  const rated = matches.filter((m) => m.outcome === 'win' || m.outcome === 'loss');
  const base = cfg.careerBaseline;
  const useBaseline = Boolean(base && base.enabled && (Number(base.wins) > 0 || Number(base.losses) > 0));
  const sinceMs = useBaseline ? Number(base.sinceMs || 0) : 0;
  const postBaseRated = useBaseline ? rated.filter((m) => (m.startedMs || 0) > sinceMs) : rated;
  const wins = (useBaseline ? Number(base.wins || 0) : 0) + postBaseRated.filter((m) => m.outcome === 'win').length;
  const losses = (useBaseline ? Number(base.losses || 0) : 0) + postBaseRated.filter((m) => m.outcome === 'loss').length;
  const totalRated = wins + losses;
  let streak = 0;
  let streakType = null;
  for (const m of rated) {
    if (!streakType) {
      streakType = m.outcome;
      streak = 1;
    } else if (m.outcome === streakType) {
      streak++;
    } else {
      break;
    }
  }

  const byMode = {};
  const byEnemyFaction = {};
  const cit2List = [];
  const cit3List = [];
  const t2List = [];
  const t3List = [];
  for (const m of rated) {
    const mc = m.matchConfig;
    if (mc && mc !== 'Replay') {
      if (!byMode[mc]) byMode[mc] = { wins: 0, total: 0 };
      byMode[mc].total++;
      if (m.outcome === 'win') byMode[mc].wins++;
    }

    for (const en of m.enemies || []) {
      const fk = en.factionName || 'Inconnue';
      if (!byEnemyFaction[fk]) byEnemyFaction[fk] = { wins: 0, total: 0, color: en.factionColor || '#94a3b8' };
      byEnemyFaction[fk].total++;
      if (m.outcome === 'win') byEnemyFaction[fk].wins++;
    }

    if (m.kpis?.citadelTimings?.II) cit2List.push(m.kpis.citadelTimings.II);
    if (m.kpis?.citadelTimings?.III) cit3List.push(m.kpis.citadelTimings.III);
    const t2 = m.kpis?.techTimings?.T2 ?? m.kpis?.citadelTimings?.II;
    const t3 = m.kpis?.techTimings?.T3 ?? m.kpis?.citadelTimings?.III;
    if (t2) t2List.push(t2);
    if (t3) t3List.push(t3);
  }

  const avg = (arr) => (arr.length ? Math.round(arr.reduce((a, b) => a + b, 0) / arr.length) : null);

  return {
    profile: {
      totalTracked: matches.length,
      ratedMatches: totalRated,
      wins,
      losses,
      winrate: totalRated ? Math.round((wins / totalRated) * 100) : 0,
      usingBaseline: useBaseline,
      streak,
      streakType,
      byMode,
      byEnemyFaction,
      avgCitadelII_s: avg(cit2List),
      avgCitadelIII_s: avg(cit3List),
      avgTechT2_s: avg(t2List),
      avgTechT3_s: avg(t3List),
    },
    matches,
  };
}

function stripInternal(m) {
  const { _telemetry, ...pub } = m;
  return pub;
}

function loadKbMeta() {
  const fallback = {
    kbVersion: '2.0',
    gameVersion: '1.0.7',
    patchLabel: 'Patch 1',
    steamBuild: '27288060',
    updatedAt: '2026-12-15',
    staleAfterDays: 14,
  };
  const p = path.join(PLUGIN_ROOT, 'knowledge', 'meta.json');
  if (!fs.existsSync(p)) return fallback;
  try {
    return { ...fallback, ...JSON.parse(fs.readFileSync(p, 'utf8')) };
  } catch {
    return fallback;
  }
}

function compareSemver(a, b) {
  const pa = String(a || '').split('.').map((n) => parseInt(n, 10) || 0);
  const pb = String(b || '').split('.').map((n) => parseInt(n, 10) || 0);
  const len = Math.max(pa.length, pb.length);
  for (let i = 0; i < len; i++) {
    const da = pa[i] || 0;
    const db = pb[i] || 0;
    if (da !== db) return da > db ? 1 : -1;
  }
  return 0;
}

function checkKnowledgeFreshness(match) {
  const kb = loadKbMeta();
  const matchVer = match?.version || null;
  const kbVer = kb.gameVersion || '1.0.7';
  const kbDateMs = Date.parse(`${kb.updatedAt}T23:59:59Z`) || 0;
  const matchMs = match?.startedMs || 0;
  const daysAfterKb = kbDateMs && matchMs ? Math.floor((matchMs - kbDateMs) / 86_400_000) : 0;
  const staleLimit = Number(kb.staleAfterDays || 14);

  if (matchVer && compareSemver(matchVer, kbVer) > 0) {
    return {
      status: 'outdated_patch',
      isOutdated: true,
      matchVersion: matchVer,
      kbVersion: kb.kbVersion,
      kbGameVersion: kbVer,
      kbPatchLabel: kb.patchLabel,
      kbUpdatedAt: kb.updatedAt,
      message: `Ce match a été joué sur la version ${matchVer}, mais la base de connaissances du Studio est encore sur ${kbVer} (${kb.patchLabel}, maj ${kb.updatedAt}). Une mise à jour de la database est requise !`,
    };
  }
  if (daysAfterKb > staleLimit) {
    return {
      status: 'stale_date',
      isOutdated: true,
      matchVersion: matchVer,
      kbVersion: kb.kbVersion,
      kbGameVersion: kbVer,
      kbPatchLabel: kb.patchLabel,
      kbUpdatedAt: kb.updatedAt,
      daysAfterKb,
      message: `Ce match date de ${daysAfterKb} jours après la dernière MAJ de la base (${kb.updatedAt}, ${kb.patchLabel}). Vérifie si un nouveau patch DoW4 est sorti et mets à jour la database !`,
    };
  }
  return {
    status: 'up_to_date',
    isOutdated: false,
    matchVersion: matchVer || kbVer,
    kbVersion: kb.kbVersion,
    kbGameVersion: kbVer,
    kbPatchLabel: kb.patchLabel,
    kbUpdatedAt: kb.updatedAt,
    message: `Base à jour (KB v${kb.kbVersion} • ${kb.patchLabel} / v${kbVer}).`,
  };
}

function getFullReplay(replayId) {
  const { matches } = buildCatalog();
  const match = replayId ? matches.find((m) => m.id === replayId) : matches[0];
  if (!match) return null;
  const coaching = loadCoaching(match.id);
  const artDir = path.join(DATA_DIR, 'artifacts', match.id);
  const artifacts = {
    sheetEcoPath: fs.existsSync(path.join(artDir, 'sheet_eco_army.jpg')) ? path.join(artDir, 'sheet_eco_army.jpg') : null,
    sheetMinimapPath: fs.existsSync(path.join(artDir, 'sheet_minimap.jpg')) ? path.join(artDir, 'sheet_minimap.jpg') : null,
  };
  return {
    ...stripInternal(match),
    streamUrl: match.hasVideo ? `${httpBase}/video?id=${encodeURIComponent(match.id)}` : null,
    telemetry: match._telemetry,
    coaching,
    artifacts,
    kbStatus: checkKnowledgeFreshness(match),
  };
}

// --- Local HTTP Server (Range video streaming + Universal Browser UI + REST + SSE) ---
let httpBase = `http://127.0.0.1:${PREFERRED_PORT}`;
const sseClients = new Map(); // res -> { role: 'mcp' | 'browser' }

function countMcpRelays() {
  let n = 0;
  for (const meta of sseClients.values()) {
    if (meta.role === 'mcp') n++;
  }
  return n;
}

function broadcastEvent(event, data, filterRole = null) {
  const msg = `event: ${event}\ndata: ${JSON.stringify(data)}\n\n`;
  for (const [res, meta] of sseClients.entries()) {
    if (filterRole && meta.role !== filterRole) continue;
    try {
      res.write(msg);
    } catch {
      sseClients.delete(res);
    }
  }
}

async function callAntigravityConvRpc(method, bodyObj) {
  const addr = process.env.ANTIGRAVITY_LS_ADDRESS;
  const csrf = process.env.ANTIGRAVITY_CSRF_TOKEN;
  if (!addr || !csrf) return null;
  const res = await fetch(`http://${addr}/product.v1.ConversationService/${method}`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'Connect-Protocol-Version': '1',
      'x-antigravity-csrf-token': csrf,
    },
    body: JSON.stringify(bodyObj || {}),
  });
  if (!res.ok) return { _httpError: res.status };
  return res.json();
}

async function relayOrStartCoachConversation(prompt, meta = {}) {
  // 1) Best path: reuse the currently open Antigravity conversation via live SSE bridge -> mcpApp.sendMessage()
  const count = countMcpRelays();
  if (count > 0) {
    broadcastEvent('relay_to_agent', { prompt, replayId: meta.replayId || null, mode: meta.mode || 'debrief' }, 'mcp');
    return { relayed: true, mode: 'reused_open_conv', count };
  }

  // 2) No open Studio pane right now: check if we have official ConversationService access
  const hasLsApi = Boolean(process.env.ANTIGRAVITY_LS_ADDRESS && process.env.ANTIGRAVITY_CSRF_TOKEN);
  if (hasLsApi) {
    const cfg = loadConfig();
    let existingAlive = false;
    if (cfg.coachConversationId) {
      try {
        const g = await callAntigravityConvRpc('GetConversation', { conversationId: cfg.coachConversationId });
        if (g && !g._httpError && g.id && !g.annotations?.archived) {
          existingAlive = true;
        }
      } catch {
        existingAlive = false;
      }
    }

    if (existingAlive) {
      // Conversation still exists (not deleted!) — don't spam a duplicate; copy prompt so user can reopen it!
      const copied = await copyTextToSystemClipboard(prompt);
      return {
        relayed: false,
        mode: 'existing_conv_closed',
        conversationId: cfg.coachConversationId,
        copied,
      };
    }

    // First time OR previous coach conversation was deleted -> create ONE clean dedicated coach conversation!
    try {
      const initPrompt = `${prompt}\n\n[Studio: appelle open_replay_studio pour garder le pont temps réel actif avec la fenêtre Bureau pour mes prochains matchs.]`;
      const created = await callAntigravityConvRpc('CreateConversation', {
        title: 'DoW4 Replay Coach',
        tags: ['dow4-studio'],
        prompt: [{ text: initPrompt }],
      });
      const newId = created?.conversation?.id || null;
      if (newId) {
        saveConfig({ coachConversationId: newId });
        return { relayed: true, mode: 'created_new_conv', conversationId: newId };
      }
    } catch {
      // fall through to clipboard fallback
    }
  }

  const copied = await copyTextToSystemClipboard(prompt);
  return { relayed: false, mode: 'clipboard_fallback', count: 0, copied };
}

function broadcastRelayStatus() {
  const count = countMcpRelays();
  broadcastEvent('relay_status', { online: count > 0, count });
}

function readUiHtml() {
  if (!fs.existsSync(UI_HTML_PATH)) {
    return `<!doctype html><html><body style="font-family:sans-serif;padding:24px;background:#0b1120;color:#e2e8f0"><h2>DoW4 Replay Studio UI non compilée</h2><p>Lance <code>node ui/build.mjs</code>.</p></body></html>`;
  }
  const html = fs.readFileSync(UI_HTML_PATH, 'utf8');
  return html.replace('__STUDIO_HTTP_BASE_PLACEHOLDER__', httpBase);
}

function readJsonBody(req) {
  return new Promise((resolve, reject) => {
    const chunks = [];
    req.on('data', (c) => chunks.push(c));
    req.on('end', () => {
      try {
        resolve(chunks.length ? JSON.parse(Buffer.concat(chunks).toString('utf8')) : {});
      } catch (e) {
        reject(e);
      }
    });
    req.on('error', reject);
  });
}

function sendJson(res, status, obj) {
  res.writeHead(status, {
    'Content-Type': 'application/json; charset=utf-8',
    'Access-Control-Allow-Origin': '*',
    'Cache-Control': 'no-store',
  });
  res.end(JSON.stringify(obj));
}

function handleVideoStream(req, res, replayId) {
  const full = getFullReplay(replayId);
  if (!full?.video?.path || !fs.existsSync(full.video.path)) {
    res.writeHead(404, { 'Access-Control-Allow-Origin': '*' });
    res.end('Video not found');
    return;
  }
  const vpath = full.video.path;
  const stat = fs.statSync(vpath);
  const fileSize = stat.size;
  const range = req.headers.range;
  const contentType = vpath.toLowerCase().endsWith('.mkv') ? 'video/x-matroska' : 'video/mp4';

  if (range) {
    const parts = range.replace(/bytes=/, '').split('-');
    const start = parseInt(parts[0], 10);
    const end = parts[1] ? Math.min(parseInt(parts[1], 10), fileSize - 1) : Math.min(start + 8 * 1024 * 1024 - 1, fileSize - 1);
    if (Number.isNaN(start) || start >= fileSize) {
      res.writeHead(416, { 'Content-Range': `bytes */${fileSize}`, 'Access-Control-Allow-Origin': '*' });
      res.end();
      return;
    }
    const chunkSize = end - start + 1;
    res.writeHead(206, {
      'Content-Range': `bytes ${start}-${end}/${fileSize}`,
      'Accept-Ranges': 'bytes',
      'Content-Length': chunkSize,
      'Content-Type': contentType,
      'Access-Control-Allow-Origin': '*',
    });
    fs.createReadStream(vpath, { start, end }).pipe(res);
  } else {
    res.writeHead(200, {
      'Content-Length': fileSize,
      'Accept-Ranges': 'bytes',
      'Content-Type': contentType,
      'Access-Control-Allow-Origin': '*',
    });
    fs.createReadStream(vpath).pipe(res);
  }
}

async function prepareQuestionPayload({ replayId, mode, at_s, start_s, end_s, question }) {
  const full = getFullReplay(replayId);
  if (!full) throw new Error('Replay introuvable');
  const outDir = path.join(DATA_DIR, 'artifacts', full.id, 'questions');
  fs.mkdirSync(outDir, { recursive: true });

  // Build concise ground-truth telemetry snapshot around the requested moment
  let telemetrySnippet = '';
  if (full.telemetry) {
    const off = full.videoOffset_s || 0;
    const tGameStart = Math.max(0, Math.round((mode === 'clip' ? start_s : at_s) - off));
    const tGameEnd = mode === 'clip' ? Math.max(tGameStart + 5, Math.round(end_s - off)) : tGameStart + 15;
    const nearCurve = (full.telemetry.curve || []).filter((p) => p.t >= tGameStart - 15 && p.t <= tGameEnd + 15);
    const lastPt = nearCurve[nearCurve.length - 1] || nearCurve[0];
    const nearKills = (full.telemetry.unitsKilled || []).filter((e) => e.t >= tGameStart - 10 && e.t <= tGameEnd + 10);
    const nearBuild = (full.telemetry.buildOrder || []).filter((e) => e.t >= tGameStart - 20 && e.t <= tGameEnd + 10).slice(-10);
    const isNec = full.economyType === 'necrons';
    const resLine = lastPt
      ? isNec
        ? `Ressources autour de ~${formatTime(lastPt.t)} (jeu): Domination=${lastPt.dom} (+${lastPt.domRate}/m)`
        : `Ressources autour de ~${formatTime(lastPt.t)} (jeu): Req=${lastPt.req} (+${lastPt.reqRate}/m) | Pow=${lastPt.pow}`
      : '';
    telemetrySnippet = [
      `Match: ${full.mapName} (${full.matchConfig} ${full.gameMode}, ${full.outcome.toUpperCase()}, durée ${formatTime(full.duration_s)})`,
      `Faction locale: ${full.localPlayer?.factionName || '?'} (${full.localPlayer?.heroName || 'Héros ?'}) vs ${(full.enemies || []).map((e) => `${e.factionShort}${e.heroName ? '/' + e.heroName : ''}`).join(', ')}`,
      isNec ? `Citadelle II: ${full.kpis?.citadelTimings?.II ? formatTime(full.kpis.citadelTimings.II) : 'non'} | III: ${full.kpis?.citadelTimings?.III ? formatTime(full.kpis.citadelTimings.III) : 'non'}` : '',
      resLine,
      nearKills.length ? `Pertes dans cette fenêtre: ${nearKills.map((k) => `${formatTime(k.t)} ${k.name}`).join(', ')}` : 'Aucune perte enregistrée dans cette fenêtre.',
      nearBuild.length ? `Prod/Recherches récentes: ${nearBuild.map((b) => `${formatTime(b.t)} ${b.name}`).join(', ')}` : '',
    ].filter(Boolean).join('\n');
  }

  let extracted = null;
  if (full.video?.path && fs.existsSync(full.video.path)) {
    if (mode === 'clip') {
      extracted = await extractClip(full.video.path, start_s, end_s, outDir, 'question');
    } else if (mode === 'frame') {
      extracted = await extractFrame(full.video.path, at_s, outDir);
    }
  }

  const userQ = (question || '').trim();
  const kbWarn = full.kbStatus?.isOutdated
    ? `⚠️ ALERTE DATABASE OBSOLÈTE : ${full.kbStatus.message} Avant ou en priorité de cette analyse, demande-moi si je veux lancer une mise à jour complète de la base de connaissances DoW4 pour la version ${full.kbStatus.matchVersion || 'actuelle'}.\n`
    : '';
  let prompt;
  if (mode === 'debrief') {
    prompt = [
      kbWarn,
      `Analyse complète de mon replay DoW4 (id: \`${full.id}\`, ${full.mapName}, ${full.matchConfig}, ${full.outcome}).`,
      userQ ? `Question spécifique : ${userQ}` : 'Fais-moi un debrief honnête (macro, timings, combats clés) basé sur la télémétrie exacte + les clips des fights décisifs, puis pousse les chapitres annotés dans le DoW4 Replay Studio (`present_coaching`).',
      telemetrySnippet ? `\n--- Télémétrie ---\n${telemetrySnippet}` : '',
    ].filter(Boolean).join('\n');
  } else if (mode === 'clip') {
    prompt = [
      `Analyse ce segment vidéo de ma partie DoW4 (\`${full.id}\`, vidéo ${formatTime(start_s)} → ${formatTime(end_s)}).`,
      extracted?.clipPath ? `Clip MP4 prêt à inspecter via read_file : \`${extracted.clipPath}\` (${extracted.size_mb} Mo)` : '',
      userQ ? `Question : ${userQ}` : 'Explique-moi ce qui se passe tactiquement (positionnement, focus-fire, micro, erreurs) et annote ce moment dans le Studio (`present_coaching`).',
      telemetrySnippet ? `\n--- Télémétrie ---\n${telemetrySnippet}` : '',
    ].filter(Boolean).join('\n');
  } else {
    prompt = [
      `Analyse cette frame précise de ma partie DoW4 (\`${full.id}\`, vidéo @ ${formatTime(at_s)}).`,
      extracted?.framePath ? `Frame native prête à inspecter via read_file : \`${extracted.framePath}\`` : '',
      extracted?.hudPath ? `Crop HUD natif : \`${extracted.hudPath}\`` : '',
      userQ ? `Question : ${userQ}` : 'Que dois-je faire / corriger à ce moment précis ? Si un schéma ou une annotation sur la frame aide, pousse-la dans le Studio (`present_coaching`).',
      telemetrySnippet ? `\n--- Télémétrie ---\n${telemetrySnippet}` : '',
    ].filter(Boolean).join('\n');
  }

  return {
    replayId: full.id,
    mode,
    extracted,
    telemetrySnippet,
    prompt,
    downloadUrl: extracted?.clipPath
      ? `${httpBase}/api/file?p=${encodeURIComponent(extracted.clipPath)}`
      : extracted?.framePath
      ? `${httpBase}/api/file?p=${encodeURIComponent(extracted.framePath)}`
      : null,
  };
}

function readFactionKnowledge(factionKey, maxChars = 4200) {
  const fileMap = {
    necrons: '03_NECRONS_PLAYBOOK.md',
    sm: '04_SPACE_MARINES_META.md',
    orks: '05_ORKS_META.md',
    admech: '06_ADMECH_META.md',
  };
  const fname = fileMap[factionKey];
  if (!fname) return '';
  const p = path.join(PLUGIN_ROOT, 'knowledge', fname);
  if (!fs.existsSync(p)) return '';
  try {
    const raw = fs.readFileSync(p, 'utf8').trim();
    return raw.length > maxChars ? raw.slice(0, maxChars) + '\n[...]' : raw;
  } catch {
    return '';
  }
}

function openFolderInExplorer(dirPath) {
  try {
    if (process.platform === 'win32') {
      const child = spawn('explorer.exe', [dirPath], { detached: true, stdio: 'ignore' });
      child.unref();
      return true;
    }
    if (process.platform === 'darwin') {
      const child = spawn('open', [dirPath], { detached: true, stdio: 'ignore' });
      child.unref();
      return true;
    }
    const child = spawn('xdg-open', [dirPath], { detached: true, stdio: 'ignore' });
    child.unref();
    return true;
  } catch {
    return false;
  }
}

function copyTextToSystemClipboard(text) {
  return new Promise((resolve) => {
    try {
      if (process.platform === 'win32') {
        const ps = spawn(
          'powershell.exe',
          ['-NoProfile', '-NonInteractive', '-Command', '[Console]::InputEncoding=[System.Text.UTF8Encoding]::new($false); Set-Clipboard -Value ([Console]::In.ReadToEnd())'],
          { windowsHide: true }
        );
        let settled = false;
        const done = (ok) => {
          if (!settled) {
            settled = true;
            resolve(ok);
          }
        };
        const timer = setTimeout(() => { try { ps.kill(); } catch {} done(false); }, 4000);
        ps.on('close', (code) => { clearTimeout(timer); done(code === 0); });
        ps.on('error', () => { clearTimeout(timer); done(false); });
        ps.stdin.end(Buffer.from(text, 'utf8'));
        return;
      }
      if (process.platform === 'darwin') {
        const p = spawn('pbcopy');
        p.on('close', (c) => resolve(c === 0));
        p.on('error', () => resolve(false));
        p.stdin.end(text, 'utf8');
        return;
      }
      if (process.platform === 'linux') {
        const cmd = process.env.WAYLAND_DISPLAY ? ['wl-copy'] : ['xclip', '-selection', 'clipboard'];
        const p = spawn(cmd[0], cmd.slice(1));
        p.on('close', (c) => resolve(c === 0));
        p.on('error', () => resolve(false));
        p.stdin.end(text, 'utf8');
        return;
      }
      resolve(false);
    } catch {
      resolve(false);
    }
  });
}

function fmtSafeTag(sec) {
  const s = Math.max(0, Math.round(sec || 0));
  const m = Math.floor(s / 60);
  const r = s % 60;
  return `${String(m).padStart(2, '0')}m${String(r).padStart(2, '0')}s`;
}

/**
 * 1-click Web AI Pack exporter (for Gemini Web / ChatGPT Web / Claude.ai without MCP):
 * - Extracts native HUD sheets + top 3 decisive fight clips (or custom clip/frame) into a clean drop-ready folder
 * - Builds a complete self-contained prompt with full Player.log telemetry + Patch 1 faction knowledge + JSON import schema
 * - Copies prompt to system clipboard AND opens the folder in Windows Explorer for instant drag-and-drop!
 */
async function exportWebPackPayload({
  replayId,
  mode = 'debrief',
  at_s,
  start_s,
  end_s,
  question,
  syncOffset,
  openFolder = true,
  copyClipboard = true,
}) {
  const full = getFullReplay(replayId);
  if (!full) throw new Error('Replay introuvable');

  const off = typeof syncOffset === 'number' && !Number.isNaN(syncOffset) ? syncOffset : (full.videoOffset_s || 0);
  const safeMap = (full.mapName || 'match').replace(/[^a-zA-Z0-9_-]+/g, '_').slice(0, 28);
  const packRoot = path.join(DATA_DIR, 'web_exports', `${full.id}_${mode}`);
  const dropDir = path.join(packRoot, `A_GLISSER_DANS_IA_${safeMap}`);
  fs.mkdirSync(dropDir, { recursive: true });

  // Clean old files inside dropDir so Ctrl+A selects ONLY fresh media for this export
  for (const f of fs.readdirSync(dropDir)) {
    try { fs.unlinkSync(path.join(dropDir, f)); } catch {}
  }

  const files = [];
  const clipDescriptions = [];
  const hasVid = Boolean(full.video?.path && fs.existsSync(full.video.path));

  if (hasVid) {
    if (mode === 'debrief') {
      const artDir = path.join(DATA_DIR, 'artifacts', full.id);
      const sheets = await generateHudSheets(full.video.path, artDir, {});
      if (sheets?.sheetEcoPath && fs.existsSync(sheets.sheetEcoPath)) {
        const dest = path.join(dropDir, '01_HUD_eco_armee.jpg');
        fs.copyFileSync(sheets.sheetEcoPath, dest);
        files.push({ name: '01_HUD_eco_armee.jpg', path: dest, kind: 'image', desc: 'Planche HUD native (ressources + barre escouades toutes les ~20s)' });
      }
      if (sheets?.sheetMinimapPath && fs.existsSync(sheets.sheetMinimapPath)) {
        const dest = path.join(dropDir, '02_HUD_minimap.jpg');
        fs.copyFileSync(sheets.sheetMinimapPath, dest);
        files.push({ name: '02_HUD_minimap.jpg', path: dest, kind: 'image', desc: 'Grille minimap toutes les ~30s (contrôle map & caméra)' });
      }

      // Pick top 3 decisive fights by severity/rating, then sort chronologically
      const allFights = full.telemetry?.fights || [];
      const topFights = [...allFights]
        .sort((a, b) => (b.totalRating || 0) - (a.totalRating || 0))
        .slice(0, 3)
        .sort((a, b) => a.gameStart_s - b.gameStart_s);

      const maxVidDur = sheets?.videoInfo?.duration_s || (full.duration_s + off + 30);
      let idx = 3;
      for (const f of topFights) {
        const vStart = Math.max(0, Math.min(maxVidDur - 10, f.gameStart_s + off));
        const rawEnd = f.gameEnd_s + off;
        const vEnd = Math.min(maxVidDur, Math.max(vStart + 18, Math.min(rawEnd, vStart + 38)));
        const tag = `${String(idx).padStart(2, '0')}_fight${f.index}_${fmtSafeTag(f.gameStart_s)}`;
        try {
          const clip = await extractClip(full.video.path, vStart, vEnd, dropDir, tag);
          if (clip?.clipPath && fs.existsSync(clip.clipPath)) {
            const niceName = `${tag}.mp4`;
            const finalPath = path.join(dropDir, niceName);
            if (clip.clipPath !== finalPath) {
              fs.renameSync(clip.clipPath, finalPath);
            }
            files.push({
              name: niceName,
              path: finalPath,
              kind: 'video',
              size_mb: clip.size_mb,
              desc: `Fight #${f.index} (jeu ${formatTime(f.gameStart_s)}–${formatTime(f.gameEnd_s)} | vidéo ${formatTime(vStart)}–${formatTime(vEnd)}) : ${f.label}`,
            });
            clipDescriptions.push(`- **${niceName}** (${clip.size_mb} Mo) : Fight #${f.index} • jeu ${formatTime(f.gameStart_s)}–${formatTime(f.gameEnd_s)} (vidéo ${Math.round(vStart)}s–${Math.round(vEnd)}s) — ${f.events.map((e) => `${formatTime(e.t)} ${e.name}`).join(', ')}`);
            idx++;
          }
        } catch {
          // skip failed clip without aborting pack
        }
      }
    } else if (mode === 'clip') {
      const s0 = Math.max(0, Math.round(start_s ?? 0));
      const s1 = Math.max(s0 + 5, Math.round(end_s ?? s0 + 30));
      const niceName = `01_clip_${fmtSafeTag(s0)}_${fmtSafeTag(s1)}.mp4`;
      const clip = await extractClip(full.video.path, s0, s1, dropDir, 'clip_sel');
      if (clip?.clipPath && fs.existsSync(clip.clipPath)) {
        const finalPath = path.join(dropDir, niceName);
        fs.renameSync(clip.clipPath, finalPath);
        files.push({ name: niceName, path: finalPath, kind: 'video', size_mb: clip.size_mb, desc: `Segment vidéo ${formatTime(s0)} → ${formatTime(s1)}` });
        clipDescriptions.push(`- **${niceName}** (${clip.size_mb} Mo) : extrait sélectionné vidéo ${formatTime(s0)}–${formatTime(s1)} (${s0}s–${s1}s)`);
      }
    } else {
      const t0 = Math.max(0, Math.round(at_s ?? 0));
      const fr = await extractFrame(full.video.path, t0, dropDir);
      if (fr?.framePath && fs.existsSync(fr.framePath)) {
        const finalFrame = path.join(dropDir, `01_frame_${fmtSafeTag(t0)}.png`);
        fs.renameSync(fr.framePath, finalFrame);
        files.push({ name: path.basename(finalFrame), path: finalFrame, kind: 'image', desc: `Frame native @ vidéo ${formatTime(t0)}` });
      }
      if (fr?.hudPath && fs.existsSync(fr.hudPath)) {
        const finalHud = path.join(dropDir, `02_hud_zoom_${fmtSafeTag(t0)}.png`);
        fs.renameSync(fr.hudPath, finalHud);
        files.push({ name: path.basename(finalHud), path: finalHud, kind: 'image', desc: `Zoom HUD @ vidéo ${formatTime(t0)}` });
      }
    }
  }

  // Build complete self-contained prompt (Zero MCP required!)
  const isNec = full.economyType === 'necrons';
  const k = full.kpis;
  const tel = full.telemetry;
  const userQ = (question || '').trim();

  const headerLines = [
    full.kbStatus?.isOutdated
      ? `> ⚠️ **ALERTE BASE DE CONNAISSANCES OBSOLÈTE** : ${full.kbStatus.message}\n> Signale-le immédiatement au début de ta réponse et demande si je souhaite mettre à jour la database (patch notes + nouvelle méta) avant d'appliquer les anciens conseils.\n`
      : '',
    `Tu es un coach expert *Warhammer 40,000: Dawn of War IV* (${full.kbStatus?.kbPatchLabel || 'Patch 1'} / v${full.kbStatus?.kbGameVersion || '1.0.7'}).`,
    `Je t'envoie ci-dessous la **télémétrie JSON officielle complète** extraite de \`Player.log\` + les fichiers joints (planches HUD natives et/ou clips vidéo MP4 des combats).`,
    `**Règle stricte anti-hallucination** : ne devine JAMAIS une ressource, un Tier ou une unité si ce n'est pas confirmé par la télémétrie ci-dessous ou visible dans les médias joints.`,
    ``,
    `## 1. Demande`,
    mode === 'debrief'
      ? (userQ || `Fais-moi un debrief complet et honnête (macro, timings, combats clés, top 3 axes d'amélioration + plan pour la prochaine game).`)
      : mode === 'clip'
      ? (userQ || `Analyse tactiquement ce segment vidéo (${formatTime(start_s)} → ${formatTime(end_s)}) : positionnement, focus-fire, micro, erreurs et quoi faire à la place.`)
      : (userQ || `Analyse cette frame précise (vidéo @ ${formatTime(at_s)}) : que dois-je faire ou corriger à cet instant exact ?`),
    ``,
    `## 2. Fiche Match & KPIs Exacts`,
    `- **Carte / Mode / Résultat** : ${full.mapName} • ${full.matchConfig} ${full.gameMode} • **${full.outcome.toUpperCase()}** • Durée : **${formatTime(full.duration_s)}**`,
    `- **Décalage vidéo estimé** : \`+${off}s\` (temps vidéo ≈ temps jeu + ${off}s)`,
    `- **Joueur local** : ${full.localPlayer?.factionName || '?'} (${full.localPlayer?.heroName || 'Commandant standard'})`,
    full.allies?.length ? `- **Allié(s)** : ${full.allies.map((a) => `${a.factionName}${a.heroName ? ' (' + a.heroName + ')' : ''}`).join(', ')}` : '',
    full.enemies?.length ? `- **Adversaire(s)** : ${full.enemies.map((e) => `${e.factionName}${e.heroName ? ' (' + e.heroName + ')' : ''}`).join(', ')}` : '',
  ].filter((x) => x !== '');

  if (k) {
    headerLines.push(`- **Combat** : ${k.unitsProduced} escouades produites | ${k.unitsLost} perdues | ${k.unitsKilled ?? '?'} tuées | ${k.vehiclesKilled ?? '?'} véhicules détruits`);
    headerLines.push(`- **Bâtiments / Map** : ${k.structuresBuilt} bâtis / ${k.structuresLost} perdus | ${k.captures} captures | ${k.researchesFinished} recherches`);
    if (isNec) {
      headerLines.push(`- **Économie Nécron (Domination uniquement — pas de Req/Pow standard)** : Pic banque **${k.maxBankDom} Dom** | Pic revenu **+${k.peakDomRate} Dom/m** | Banking (≥70 Dom) : **${formatTime(k.bankingSeconds)}**`);
      headerLines.push(`- **Timings Citadelle** : II = ${k.citadelTimings?.II ? formatTime(k.citadelTimings.II) : 'jamais'} | III = ${k.citadelTimings?.III ? formatTime(k.citadelTimings.III) : 'jamais'} | IV = ${k.citadelTimings?.IV ? formatTime(k.citadelTimings.IV) : 'jamais'}`);
    } else {
      headerLines.push(`- **Économie** : Total gagné ${k.totalReqEarned ?? '?'} Req / ${k.totalPowEarned ?? '?'} Pow | Pic banque **${k.maxBankReq} Req** | Pic revenu **+${k.peakReqRate} Req/m** | Banking (≥650 Req) : **${formatTime(k.bankingSeconds)}**`);
    }
    if (full.autoFlags?.length) {
      headerLines.push(`- **Alertes auto** : ${full.autoFlags.map((fl) => `${fl.title} (${fl.detail})`).join(' ; ')}`);
    }
  }

  if (files.length) {
    headerLines.push(``, `## 3. Médias Joints dans ce Message`);
    for (const f of files) {
      headerLines.push(`- **${f.name}**${f.size_mb ? ` (${f.size_mb} Mo)` : ''} : ${f.desc}`);
    }
  }

  if (tel?.curve?.length) {
    const step = Math.max(1, Math.floor(tel.curve.length / 18));
    const sampled = tel.curve.filter((_, i) => i % step === 0 || i === tel.curve.length - 1);
    headerLines.push(``, `## 4. Courbe Économique (Jeu)`);
    headerLines.push(
      sampled
        .map((p) =>
          isNec
            ? `${formatTime(p.t)}: ${p.dom} Dom (+${p.domRate}/m, dép -${p.domSpentRate}/m)`
            : `${formatTime(p.t)}: ${p.req} Req (+${p.reqRate}/m) / ${p.pow} Pow`
        )
        .join('\n')
    );
  }

  if (tel?.buildOrder?.length) {
    const bo = tel.buildOrder.filter((e) => e.kind !== 'capture').slice(0, 85);
    headerLines.push(``, `## 5. Build Order & Techs Complet (${bo.length} événements)`);
    headerLines.push(bo.map((e) => `${formatTime(e.t)} [${e.kind}] ${e.name}`).join('\n'));
  }

  if (tel?.fights?.length) {
    headerLines.push(``, `## 6. Combats Détectés (Jeu → Vidéo)`);
    for (const f of tel.fights) {
      headerLines.push(`- Fight #${f.index} [${f.severity}] jeu ${formatTime(f.gameStart_s)}–${formatTime(f.gameEnd_s)} (vidéo ~${f.gameStart_s + off}s–${f.gameEnd_s + off}s) : ${f.events.map((e) => `${formatTime(e.t)} ${e.name}`).join(', ')}`);
    }
  }

  if (clipDescriptions.length) {
    headerLines.push(``, `## 7. Clips Vidéo Inclus`);
    headerLines.push(...clipDescriptions);
  }

  // Embed Patch 1 faction knowledge (local faction + primary enemy faction)
  const localKb = readFactionKnowledge(full.localPlayer?.factionKey, 4500);
  const enemyKeys = [...new Set((full.enemies || []).map((e) => e.factionKey).filter((fk) => fk && fk !== full.localPlayer?.factionKey))];
  const enemyKb = enemyKeys.length ? readFactionKnowledge(enemyKeys[0], 2600) : '';
  if (localKb || enemyKb) {
    headerLines.push(``, `## 8. Référentiel Méta DoW4 Patch 1 (Build 27288060)`);
    if (localKb) headerLines.push(localKb);
    if (enemyKb) headerLines.push(``, enemyKb);
  }

  // Output schema so user can paste AI reply right back into DoW4 Replay Studio!
  headerLines.push(
    ``,
    `## 9. Format Attendu + Bloc JSON pour DoW4 Replay Studio`,
    `1. Donne d'abord ton debrief clair et structuré en français.`,
    `2. Termine TOUJOURS par un bloc \`\`\`json exactement au format ci-dessous (les temps \`time\` / \`end_time\` doivent être en **secondes VIDÉO** ≈ temps jeu + ${off}, et les coordonnées \`x1,y1,x2,y2\` entre 0 et 100 % de l'écran) afin que je puisse l'importer en 1 clic dans mon DoW4 Replay Studio :`,
    '```json',
    JSON.stringify(
      {
        summary: 'Verdict en 1-2 phrases',
        seek_seconds: tel?.fights?.[0] ? tel.fights[0].gameStart_s + off : 60,
        chapters: [
          {
            time: 120,
            end_time: 145,
            title: 'Titre court du moment clé',
            severity: 'warn',
            note: 'Explication tactique concrète',
            annotations: [
              { type: 'circle', x1: 50, y1: 50, r: 8, color: '#ef4444', text: 'Danger' },
              { type: 'arrow', x1: 45, y1: 60, x2: 65, y2: 50, color: '#10b981', text: 'Flank / Recul' },
            ],
          },
        ],
        diagram: {
          title: 'Schéma tactique clé',
          subtitle: `${full.mapName} (${full.matchConfig})`,
          svg: '<svg viewBox="0 0 800 460" xmlns="http://www.w3.org/2000/svg">...</svg>',
          legend: ['Point clé 1', 'Point clé 2'],
        },
      },
      null,
      2
    ),
    '```'
  );

  const prompt = headerLines.join('\n');
  const promptBackupPath = path.join(packRoot, 'PROMPT_COMPLET.txt');
  fs.writeFileSync(promptBackupPath, prompt, 'utf8');

  const copiedToClipboard = copyClipboard ? await copyTextToSystemClipboard(prompt) : false;
  const folderOpened = openFolder ? openFolderInExplorer(dropDir) : false;

  return {
    replayId: full.id,
    mode,
    dropDir,
    promptBackupPath,
    files: files.map((f) => ({
      name: f.name,
      kind: f.kind,
      size_mb: f.size_mb ?? null,
      desc: f.desc,
      downloadUrl: `${httpBase}/api/file?p=${encodeURIComponent(f.path)}`,
    })),
    prompt,
    promptLength: prompt.length,
    copiedToClipboard,
    folderOpened,
  };
}

/**
 * Parses a pasted AI response (pure JSON OR full Gemini/ChatGPT markdown text containing a ```json block)
 * and loads the coaching chapters, SVG video annotations, and tactical diagram straight into the Studio!
 */
function importCoachingFromText(replayId, rawText) {
  const txt = String(rawText || '').trim();
  if (!txt) throw new Error('Colle la réponse de Gemini / ChatGPT (contenant le bloc JSON).');

  const candidates = [];
  // 1) All ```json ... ``` or ``` ... ``` fenced code blocks (prefer last valid coaching JSON)
  const fenceRe = /```(?:json)?\s*([\s\S]*?)```/gi;
  let m;
  while ((m = fenceRe.exec(txt)) !== null) {
    candidates.push(m[1].trim());
  }
  // 2) Entire raw text (in case user pasted raw JSON)
  candidates.push(txt);
  // 3) Fallback outermost { ... } slice
  const firstBrace = txt.indexOf('{');
  const lastBrace = txt.lastIndexOf('}');
  if (firstBrace >= 0 && lastBrace > firstBrace) {
    candidates.push(txt.slice(firstBrace, lastBrace + 1));
  }

  let parsed = null;
  for (let i = candidates.length - 1; i >= 0; i--) {
    try {
      const obj = JSON.parse(candidates[i]);
      if (obj && typeof obj === 'object' && (Array.isArray(obj.chapters) || obj.diagram || obj.summary)) {
        parsed = obj;
        break;
      }
    } catch {
      // try next candidate
    }
  }
  if (!parsed) {
    throw new Error('Aucun bloc JSON de coaching valide trouvé dans le texte collé. Vérifie que la réponse contient le bloc ```json avec "chapters" ou "summary".');
  }

  const validTypes = new Set(['arrow', 'circle', 'rect', 'zone', 'label']);
  const validSev = new Set(['good', 'warn', 'critical', 'info']);
  const chapters = Array.isArray(parsed.chapters)
    ? parsed.chapters
        .filter((c) => c && typeof c === 'object' && typeof Number(c.time) === 'number' && !Number.isNaN(Number(c.time)))
        .map((c) => ({
          time: Number(c.time),
          end_time: c.end_time !== undefined && !Number.isNaN(Number(c.end_time)) ? Number(c.end_time) : undefined,
          title: String(c.title || 'Moment clé'),
          severity: validSev.has(c.severity) ? c.severity : 'info',
          note: String(c.note || ''),
          annotations: Array.isArray(c.annotations)
            ? c.annotations
                .filter((a) => a && validTypes.has(a.type) && !Number.isNaN(Number(a.x1)) && !Number.isNaN(Number(a.y1)))
                .map((a) => ({
                  type: a.type,
                  x1: Number(a.x1),
                  y1: Number(a.y1),
                  ...(a.x2 !== undefined ? { x2: Number(a.x2) } : {}),
                  ...(a.y2 !== undefined ? { y2: Number(a.y2) } : {}),
                  ...(a.r !== undefined ? { r: Number(a.r) } : {}),
                  ...(a.w !== undefined ? { w: Number(a.w) } : {}),
                  ...(a.h !== undefined ? { h: Number(a.h) } : {}),
                  ...(a.color ? { color: String(a.color) } : {}),
                  ...(a.text ? { text: String(a.text) } : {}),
                }))
            : [],
        }))
    : [];

  const diagram =
    parsed.diagram && typeof parsed.diagram === 'object' && typeof parsed.diagram.svg === 'string' && parsed.diagram.svg.includes('<svg')
      ? {
          title: String(parsed.diagram.title || 'Schéma Tactique'),
          subtitle: parsed.diagram.subtitle ? String(parsed.diagram.subtitle) : undefined,
          svg: parsed.diagram.svg,
          legend: Array.isArray(parsed.diagram.legend) ? parsed.diagram.legend.map(String) : [],
        }
      : null;

  const saved = saveCoaching(replayId, {
    summary: String(parsed.summary || 'Coaching importé depuis IA Web.'),
    chapters,
    diagram,
  });

  const seek = typeof parsed.seek_seconds === 'number' ? parsed.seek_seconds : chapters[0]?.time ?? null;
  const focusTab = chapters.length ? 'replay' : diagram ? 'diagram' : 'stats';
  const payload = {
    action: 'present_coaching',
    httpBase,
    replayId,
    tab: focusTab,
    seekSeconds: seek,
    coaching: saved,
  };
  broadcastEvent('studio_command', payload);
  return { ok: true, coaching: saved, tab: focusTab, seekSeconds: seek };
}

function startHttpServer() {
  return new Promise((resolve) => {
    const server = http.createServer(async (req, res) => {
      try {
        const u = new URL(req.url || '/', 'http://127.0.0.1');
        if (req.method === 'OPTIONS') {
          res.writeHead(204, {
            'Access-Control-Allow-Origin': '*',
            'Access-Control-Allow-Methods': 'GET, POST, OPTIONS',
            'Access-Control-Allow-Headers': 'Content-Type',
          });
          res.end();
          return;
        }

        if (u.pathname === '/' || u.pathname === '/studio.html') {
          res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8', 'Cache-Control': 'no-store' });
          res.end(readUiHtml());
          return;
        }

        if (u.pathname === '/video') {
          handleVideoStream(req, res, u.searchParams.get('id'));
          return;
        }

        if (u.pathname === '/api/events') {
          const role = u.searchParams.get('role') === 'mcp' ? 'mcp' : 'browser';
          res.writeHead(200, {
            'Content-Type': 'text/event-stream',
            'Cache-Control': 'no-cache',
            Connection: 'keep-alive',
            'Access-Control-Allow-Origin': '*',
          });
          sseClients.set(res, { role });
          const relayCount = countMcpRelays();
          res.write(`event: ready\ndata: ${JSON.stringify({ httpBase, relayOnline: relayCount > 0, relayCount })}\n\n`);
          if (role === 'mcp') broadcastRelayStatus();
          req.on('close', () => {
            sseClients.delete(res);
            if (role === 'mcp') broadcastRelayStatus();
          });
          return;
        }

        if (u.pathname === '/api/relay-to-agent' && req.method === 'POST') {
          const body = await readJsonBody(req);
          const prompt = String(body.prompt || '').trim();
          if (!prompt) return sendJson(res, 400, { error: 'Prompt vide' });
          const out = await relayOrStartCoachConversation(prompt, { replayId: body.replayId, mode: body.mode });
          sendJson(res, 200, out);
          return;
        }

        if (u.pathname === '/api/replays' && req.method === 'GET') {
          const cat = buildCatalog();
          sendJson(res, 200, {
            profile: cat.profile,
            matches: cat.matches.map(stripInternal),
            httpBase,
            mcpRelayOnline: countMcpRelays() > 0,
            canCreateConv: Boolean(process.env.ANTIGRAVITY_LS_ADDRESS && process.env.ANTIGRAVITY_CSRF_TOKEN),
            ocrScan: ocrScanState,
          });
          return;
        }

        if (u.pathname === '/api/scan-outcomes' && req.method === 'POST') {
          const body = await readJsonBody(req);
          const st = startBackgroundOutcomeScan(Boolean(body?.force));
          sendJson(res, 200, { ok: true, ocrScan: st });
          return;
        }

        if (u.pathname === '/api/replay' && req.method === 'GET') {
          const full = getFullReplay(u.searchParams.get('id'));
          if (!full) return sendJson(res, 404, { error: 'Not found' });
          sendJson(res, 200, full);
          return;
        }

        if (u.pathname === '/api/config' && req.method === 'GET') {
          sendJson(res, 200, loadConfig());
          return;
        }

        if (u.pathname === '/api/config' && req.method === 'POST') {
          const body = await readJsonBody(req);
          sendJson(res, 200, saveConfig(body));
          return;
        }

        if (u.pathname === '/api/set-outcome' && req.method === 'POST') {
          const body = await readJsonBody(req);
          if (!body?.replayId) return sendJson(res, 400, { error: 'replayId requis' });
          const saved = saveOutcomeOverride(body.replayId, {
            ...(body.outcome !== undefined ? { outcome: body.outcome } : {}),
            ...(body.matchConfig !== undefined ? { matchConfig: body.matchConfig } : {}),
          });
          const cat = buildCatalog();
          sendJson(res, 200, { ok: true, override: saved, profile: cat.profile });
          return;
        }

        if (u.pathname === '/api/delete-replay' && req.method === 'POST') {
          const body = await readJsonBody(req);
          if (!body?.replayId) return sendJson(res, 400, { error: 'replayId requis' });
          const catBefore = buildCatalog();
          const target = catBefore.matches.find((m) => m.id === body.replayId);
          let deletedFile = false;
          if (target?.video?.path && fs.existsSync(target.video.path)) {
            try {
              fs.unlinkSync(target.video.path);
              deletedFile = true;
            } catch {}
          }
          saveOutcomeOverride(body.replayId, { deleted: true });
          const catAfter = buildCatalog();
          sendJson(res, 200, { ok: true, deletedFile, profile: catAfter.profile });
          return;
        }

        if (u.pathname === '/api/prepare-question' && req.method === 'POST') {
          const body = await readJsonBody(req);
          const result = await prepareQuestionPayload(body);
          sendJson(res, 200, result);
          return;
        }

        if (u.pathname === '/api/export-web-pack' && req.method === 'POST') {
          const body = await readJsonBody(req);
          const result = await exportWebPackPayload(body);
          sendJson(res, 200, result);
          return;
        }

        if (u.pathname === '/api/import-coaching' && req.method === 'POST') {
          const body = await readJsonBody(req);
          const result = importCoachingFromText(body.replayId, body.rawText);
          sendJson(res, 200, result);
          return;
        }

        if (u.pathname === '/api/open-folder' && req.method === 'POST') {
          const body = await readJsonBody(req);
          const resolved = path.resolve(String(body.dir || ''));
          if (!resolved.startsWith(path.resolve(DATA_DIR)) || !fs.existsSync(resolved)) {
            return sendJson(res, 403, { error: 'Forbidden' });
          }
          const ok = openFolderInExplorer(resolved);
          sendJson(res, 200, { ok });
          return;
        }

        if (u.pathname === '/api/analyze' && req.method === 'POST') {
          const body = await readJsonBody(req);
          const full = getFullReplay(body.replayId);
          if (!full) return sendJson(res, 404, { error: 'Replay introuvable' });
          const artDir = path.join(DATA_DIR, 'artifacts', full.id);
          let sheets = null;
          if (full.video?.path && fs.existsSync(full.video.path)) {
            sheets = await generateHudSheets(full.video.path, artDir, {});
          }
          sendJson(res, 200, { replayId: full.id, sheets, telemetryAvailable: Boolean(full.telemetry) });
          return;
        }

        if (u.pathname === '/api/file' && req.method === 'GET') {
          const p = u.searchParams.get('p') || '';
          const resolved = path.resolve(p);
          if (!resolved.startsWith(path.resolve(DATA_DIR)) || !fs.existsSync(resolved)) {
            res.writeHead(403, { 'Access-Control-Allow-Origin': '*' });
            res.end('Forbidden');
            return;
          }
          const ext = path.extname(resolved).toLowerCase();
          const mime = ext === '.mp4' ? 'video/mp4' : ext === '.png' ? 'image/png' : 'image/jpeg';
          res.writeHead(200, {
            'Content-Type': mime,
            'Access-Control-Allow-Origin': '*',
            'Content-Disposition': `inline; filename="${path.basename(resolved)}"`,
          });
          fs.createReadStream(resolved).pipe(res);
          return;
        }

        res.writeHead(404);
        res.end('Not found');
      } catch (err) {
        sendJson(res, 500, { error: err?.message || String(err) });
      }
    });

    server.on('error', (err) => {
      if (err.code === 'EADDRINUSE') {
        server.listen(0, '127.0.0.1');
      } else {
        console.error('[dow4-studio] HTTP error:', err.message);
        resolve(null);
      }
    });

    server.listen(PREFERRED_PORT, '127.0.0.1', () => {
      const addr = server.address();
      if (addr && typeof addr === 'object') {
        httpBase = `http://127.0.0.1:${addr.port}`;
      }
      console.error(`[dow4-studio] Local HTTP Studio ready at ${httpBase}`);
      setTimeout(() => {
        try { startBackgroundOutcomeScan(false); } catch {}
      }, 2500);
      resolve(server);
    });
  });
}

// --- MCP Server ---
async function main() {
  await startHttpServer();

  if (WEB_ONLY) {
    console.error(`[dow4-studio] Running in standalone web mode -> ${httpBase}`);
    return;
  }

  const mcp = new McpServer({
    name: 'dow4-replay-studio',
    version: '1.0.0',
  });

  const uiMeta = {
    ui: {
      prefersBorder: false,
      csp: {
        resourceDomains: [httpBase],
        connectDomains: [httpBase],
      },
    },
  };

  mcp.registerResource(
    'DoW4 Replay Studio App',
    APP_URI,
    {
      mimeType: APP_MIME,
      description: 'Interactive League-style Dawn of War IV Match History, Telemetry Graphs, Video Replay Player & Live Coaching Studio',
      _meta: uiMeta,
    },
    async () => ({
      contents: [
        {
          uri: APP_URI,
          mimeType: APP_MIME,
          text: readUiHtml(),
          _meta: uiMeta,
        },
      ],
    })
  );

  const PANE_META = {
    ui: { resourceUri: APP_URI },
    'com.google.antigravity/ui': {
      entrypoints: [
        { type: 'aux_pane', title: 'DoW4 Studio', hideFloatingComposer: true },
        { type: 'global', title: 'DoW4 Studio' },
      ],
    },
  };

  const AUX_ONLY_META = {
    ui: { resourceUri: APP_URI },
    'com.google.antigravity/ui': {
      entrypoints: [{ type: 'aux_pane', title: 'DoW4 Studio', hideFloatingComposer: true }],
    },
  };

  const APP_ONLY_META = { ui: { visibility: ['app'] } };

  // 1) Open or drive the Replay Studio UI
  mcp.registerTool(
    'open_replay_studio',
    {
      title: 'Open DoW4 Replay Studio',
      description: 'Opens the interactive DoW4 Replay Studio in the side pane (Match History, Stats, Graphs, Video Replay, Live Annotations, Tactical Diagram). Optionally pre-selects a replay, tab, or timestamp.',
      inputSchema: {
        replay_id: z.string().optional().describe('Optional match/replay ID to open immediately'),
        tab: z.enum(['history', 'stats', 'graphs', 'replay', 'diagram']).optional().describe('Initial view tab'),
        seek_seconds: z.number().optional().describe('Optional video seek position in seconds'),
      },
      _meta: PANE_META,
    },
    async (args = {}) => {
      const cat = buildCatalog();
      const targetId = args.replay_id || cat.matches[0]?.id || null;
      const initialView = {
        action: 'open',
        httpBase,
        tab: args.tab || (args.replay_id ? 'replay' : 'history'),
        replayId: targetId,
        seekSeconds: typeof args.seek_seconds === 'number' ? args.seek_seconds : null,
      };
      broadcastEvent('studio_command', initialView);
      return {
        content: [
          {
            type: 'text',
            text: `DoW4 Replay Studio ouvert (${cat.profile.totalTracked} replays détectés, ${cat.profile.wins}V/${cat.profile.losses}D). URL navigateur universelle : ${httpBase}`,
          },
        ],
        structuredContent: initialView,
      };
    }
  );

  // 2) Agent-driven Coaching Presentation (pushes chapters + SVG overlays + tactical diagram LIVE into side pane & browser!)
  const AnnotationSchema = z.object({
    type: z.enum(['arrow', 'circle', 'rect', 'zone', 'label']),
    x1: z.number().describe('Start/center X in 0..100 (% of video width)'),
    y1: z.number().describe('Start/center Y in 0..100 (% of video height)'),
    x2: z.number().optional().describe('End X for arrow (0..100)'),
    y2: z.number().optional().describe('End Y for arrow (0..100)'),
    r: z.number().optional().describe('Radius for circle/zone (0..50)'),
    w: z.number().optional().describe('Width for rect (0..100)'),
    h: z.number().optional().describe('Height for rect (0..100)'),
    color: z.string().optional().describe('Hex color, e.g. #ef4444 (danger), #10b981 (good), #f59e0b (warn), #38bdf8 (info)'),
    text: z.string().optional().describe('Short label rendered cleanly next to annotation'),
  });

  const ChapterSchema = z.object({
    time: z.number().describe('Video timestamp in seconds where this coaching point starts'),
    end_time: z.number().optional().describe('Optional end timestamp in seconds (defaults to time + 12)'),
    title: z.string().describe('Short punchy chapter title'),
    severity: z.enum(['good', 'warn', 'critical', 'info']).optional(),
    note: z.string().describe('Coaching explanation shown when user clicks/reaches this chapter'),
    annotations: z.array(AnnotationSchema).optional().describe('Visual SVG annotations drawn directly over the video frame'),
  });

  mcp.registerTool(
    'present_coaching',
    {
      title: 'Present Visual Coaching in Studio',
      description: 'Drives the DoW4 Replay Studio side pane (and local browser view) with timestamped video chapters, live SVG overlay annotations (arrows, circles, zones, labels) drawn directly over the replay, and/or an interactive tactical SVG diagram.',
      inputSchema: {
        replay_id: z.string().describe('Replay ID from list_replays'),
        summary: z.string().describe('Concise verdict / headline summary'),
        tab: z.enum(['replay', 'diagram', 'stats']).optional().describe('Which tab to focus (default: replay if chapters provided, else diagram)'),
        seek_seconds: z.number().optional().describe('Video timestamp to jump to immediately'),
        chapters: z.array(ChapterSchema).optional().describe('Timestamped video commentary chapters with optional visual annotations'),
        diagram: z
          .object({
            title: z.string(),
            subtitle: z.string().optional(),
            svg: z.string().describe('Clean self-contained <svg viewBox="0 0 800 460">...</svg> tactical diagram'),
            legend: z.array(z.string()).optional(),
          })
          .optional()
          .describe('Optional interactive tactical diagram rendered in the Schéma Tactique tab'),
      },
      _meta: AUX_ONLY_META,
    },
    async (args) => {
      const saved = saveCoaching(args.replay_id, {
        summary: args.summary,
        chapters: args.chapters || [],
        diagram: args.diagram || null,
      });
      const focusTab = args.tab || (args.chapters?.length ? 'replay' : args.diagram ? 'diagram' : 'stats');
      const seek = typeof args.seek_seconds === 'number' ? args.seek_seconds : args.chapters?.[0]?.time ?? null;
      const payload = {
        action: 'present_coaching',
        httpBase,
        replayId: args.replay_id,
        tab: focusTab,
        seekSeconds: seek,
        coaching: saved,
      };
      broadcastEvent('studio_command', payload);
      return {
        content: [
          {
            type: 'text',
            text: `Coaching visuel poussé dans DoW4 Replay Studio pour ${args.replay_id} (${saved.chapters.length} chapitre(s)${saved.diagram ? ' + schéma tactique' : ''}).`,
          },
        ],
        structuredContent: payload,
      };
    }
  );

  // 3) List replays with telemetry metadata
  mcp.registerTool(
    'list_replays',
    {
      title: 'List DoW4 Replays & Telemetry',
      description: 'Lists available Dawn of War IV matches paired with exact Player.log telemetry (win/loss, 1v1/2v2, map, factions, Citadel timings, auto-detected fight count, video status).',
      inputSchema: {
        limit: z.number().optional().describe('Max matches to return (default 20)'),
      },
    },
    async ({ limit = 20 } = {}) => {
      const cat = buildCatalog();
      const slice = cat.matches.slice(0, limit).map((m) => ({
        id: m.id,
        startedAt: m.startedAt,
        mapName: m.mapName,
        matchConfig: m.matchConfig,
        gameMode: m.gameMode,
        outcome: m.outcome,
        duration: formatTime(m.duration_s),
        localFaction: m.localPlayer?.factionName || null,
        localHero: m.localPlayer?.heroName || null,
        enemies: (m.enemies || []).map((e) => `${e.factionShort}${e.heroName ? ' (' + e.heroName + ')' : ''}`),
        fightsCount: m.fightsCount,
        hasVideo: m.hasVideo,
        hasCoaching: m.hasCoaching,
        citadelII: m.kpis?.citadelTimings?.II ? formatTime(m.kpis.citadelTimings.II) : null,
        citadelIII: m.kpis?.citadelTimings?.III ? formatTime(m.kpis.citadelTimings.III) : null,
        maxBankDom: m.kpis?.maxBankDom ?? null,
      }));
      return {
        content: [{ type: 'text', text: JSON.stringify({ profile: cat.profile, matches: slice }, null, 2) }],
      };
    }
  );

  // 4) Local zero-quota analysis: exact telemetry + native HUD contact sheets + fight windows
  mcp.registerTool(
    'analyze_replay_local',
    {
      title: 'Analyze Replay Locally (Zero-Quota Telemetry + Native HUD Sheets)',
      description: 'Runs local zero-quota analysis on a replay: returns exact Player.log telemetry (economy curve summary, banking windows, exact Citadel/tech timings, unit production/kill log, auto-detected fight windows [start..end]) and optionally generates native-resolution HUD contact sheets (sheet_eco_army.jpg, sheet_minimap.jpg, end screens) via ffmpeg.',
      inputSchema: {
        replay_id: z.string().optional().describe('Replay ID (defaults to most recent match)'),
        generate_sheets: z.boolean().optional().describe('Generate native HUD contact sheets via ffmpeg (default true if video exists)'),
      },
    },
    async ({ replay_id, generate_sheets = true } = {}) => {
      const full = getFullReplay(replay_id);
      if (!full) {
        return { content: [{ type: 'text', text: 'Aucun replay trouvé.' }], isError: true };
      }
      const artDir = path.join(DATA_DIR, 'artifacts', full.id);
      let sheets = null;
      if (generate_sheets && full.video?.path && fs.existsSync(full.video.path)) {
        sheets = await generateHudSheets(full.video.path, artDir, {});
      }

      const off = full.videoOffset_s || 0;
      const fightsWithVideoTimes = (full.telemetry?.fights || []).map((f) => ({
        ...f,
        videoStart_s: f.gameStart_s + off,
        videoEnd_s: f.gameEnd_s + off,
      }));

      const summary = {
        id: full.id,
        mapName: full.mapName,
        matchConfig: full.matchConfig,
        gameMode: full.gameMode,
        version: full.version,
        kbStatus: full.kbStatus,
        outcome: full.outcome,
        duration_s: full.duration_s,
        videoOffset_s: off,
        localPlayer: full.localPlayer,
        allies: full.allies,
        enemies: full.enemies,
        kpis: full.kpis,
        autoFlags: full.autoFlags,
        fights: fightsWithVideoTimes,
        buildOrder: full.telemetry?.buildOrder || [],
        videoPath: full.video?.path || null,
        sheets,
      };
      return {
        content: [{ type: 'text', text: JSON.stringify(summary, null, 2) }],
      };
    }
  );

  // 5) Extract exact frame or fight clip on demand
  mcp.registerTool(
    'extract_frame_or_clip',
    {
      title: 'Extract Native Frame or Fight Clip',
      description: 'Extracts either a native-resolution frame + zoomed HUD crop (mode="frame") OR a lightweight 720p/12fps MP4 fight clip (mode="clip") to inspect via read_file.',
      inputSchema: {
        replay_id: z.string().describe('Replay ID'),
        mode: z.enum(['frame', 'clip']),
        at_seconds: z.number().optional().describe('Video timestamp in seconds (for mode="frame")'),
        start_seconds: z.number().optional().describe('Clip start in video seconds (for mode="clip")'),
        end_seconds: z.number().optional().describe('Clip end in video seconds (for mode="clip")'),
        label: z.string().optional().describe('Optional filename label'),
      },
    },
    async ({ replay_id, mode, at_seconds, start_seconds, end_seconds, label }) => {
      const full = getFullReplay(replay_id);
      if (!full?.video?.path || !fs.existsSync(full.video.path)) {
        return { content: [{ type: 'text', text: 'Vidéo introuvable pour ce replay.' }], isError: true };
      }
      const outDir = path.join(DATA_DIR, 'artifacts', full.id, 'extracts');
      const res =
        mode === 'clip'
          ? await extractClip(full.video.path, start_seconds ?? 0, end_seconds ?? (start_seconds ?? 0) + 30, outDir, label || 'fight')
          : await extractFrame(full.video.path, at_seconds ?? 0, outDir);
      return { content: [{ type: 'text', text: JSON.stringify(res, null, 2) }] };
    }
  );

  // --- App-only tools (hidden from model, zero trajectory bloat!) ---
  mcp.registerTool(
    'app_get_catalog',
    { title: 'App: Get Catalog', inputSchema: {}, _meta: APP_ONLY_META },
    async () => {
      const cat = buildCatalog();
      return {
        content: [{ type: 'text', text: 'ok' }],
        structuredContent: { profile: cat.profile, matches: cat.matches.map(stripInternal), httpBase, config: loadConfig() },
      };
    }
  );

  mcp.registerTool(
    'app_load_replay',
    {
      title: 'App: Load Replay',
      inputSchema: { replay_id: z.string() },
      _meta: APP_ONLY_META,
    },
    async ({ replay_id }) => {
      const full = getFullReplay(replay_id);
      return {
        content: [{ type: 'text', text: full ? 'ok' : 'not_found' }],
        structuredContent: full || { error: 'Not found' },
      };
    }
  );

  mcp.registerTool(
    'app_prepare_question',
    {
      title: 'App: Prepare Frame/Clip Question',
      inputSchema: {
        replayId: z.string(),
        mode: z.enum(['frame', 'clip', 'debrief']),
        at_s: z.number().optional(),
        start_s: z.number().optional(),
        end_s: z.number().optional(),
        question: z.string().optional(),
      },
      _meta: APP_ONLY_META,
    },
    async (args) => {
      const res = await prepareQuestionPayload(args);
      return { content: [{ type: 'text', text: 'ok' }], structuredContent: res };
    }
  );

  mcp.registerTool(
    'app_save_config',
    {
      title: 'App: Save Studio Config',
      inputSchema: {
        videoDirs: z.array(z.string()).optional(),
        playerLogPath: z.string().optional(),
        defaultVideoOffset_s: z.number().optional(),
        careerBaseline: z
          .object({
            enabled: z.boolean(),
            wins: z.number(),
            losses: z.number(),
            sinceMs: z.number(),
          })
          .nullable()
          .optional(),
      },
      _meta: APP_ONLY_META,
    },
    async (args) => {
      const saved = saveConfig(args);
      return { content: [{ type: 'text', text: 'ok' }], structuredContent: saved };
    }
  );

  mcp.registerTool(
    'app_export_web_pack',
    {
      title: 'App: 1-Click Web AI Pack (Gemini/ChatGPT/Claude Web)',
      inputSchema: {
        replayId: z.string(),
        mode: z.enum(['frame', 'clip', 'debrief']).optional(),
        at_s: z.number().optional(),
        start_s: z.number().optional(),
        end_s: z.number().optional(),
        question: z.string().optional(),
        syncOffset: z.number().optional(),
        openFolder: z.boolean().optional(),
        copyClipboard: z.boolean().optional(),
      },
      _meta: APP_ONLY_META,
    },
    async (args) => {
      const res = await exportWebPackPayload(args);
      return { content: [{ type: 'text', text: 'ok' }], structuredContent: res };
    }
  );

  mcp.registerTool(
    'app_import_coaching',
    {
      title: 'App: Import Coaching JSON from Web AI',
      inputSchema: {
        replayId: z.string(),
        rawText: z.string(),
      },
      _meta: APP_ONLY_META,
    },
    async ({ replayId, rawText }) => {
      const res = importCoachingFromText(replayId, rawText);
      return { content: [{ type: 'text', text: 'ok' }], structuredContent: res };
    }
  );

  mcp.registerTool(
    'app_open_folder',
    {
      title: 'App: Open Export Folder',
      inputSchema: { dir: z.string() },
      _meta: APP_ONLY_META,
    },
    async ({ dir }) => {
      const resolved = path.resolve(String(dir || ''));
      if (!resolved.startsWith(path.resolve(DATA_DIR)) || !fs.existsSync(resolved)) {
        return { content: [{ type: 'text', text: 'forbidden' }], structuredContent: { ok: false } };
      }
      return { content: [{ type: 'text', text: 'ok' }], structuredContent: { ok: openFolderInExplorer(resolved) } };
    }
  );

  mcp.registerTool(
    'app_set_outcome',
    {
      title: 'App: Set Win/Loss Outcome for Video-Only Replay',
      inputSchema: {
        replayId: z.string(),
        outcome: z.enum(['win', 'loss', 'unknown']),
        matchConfig: z.string().optional(),
      },
      _meta: APP_ONLY_META,
    },
    async ({ replayId, outcome, matchConfig }) => {
      const saved = saveOutcomeOverride(replayId, {
        outcome,
        ...(matchConfig !== undefined ? { matchConfig } : {}),
      });
      const cat = buildCatalog();
      return { content: [{ type: 'text', text: 'ok' }], structuredContent: { ok: true, override: saved, profile: cat.profile } };
    }
  );

  const transport = new StdioServerTransport();
  await mcp.connect(transport);
  console.error('[dow4-studio] MCP stdio server connected');
}

main().catch((err) => {
  console.error('[dow4-studio] Fatal:', err);
  process.exit(1);
});
