import {
  App,
  applyDocumentTheme,
  applyHostStyleVariables,
} from '@modelcontextprotocol/ext-apps';

declare global {
  interface Window {
    __STUDIO_HTTP_BASE__?: string;
  }
}

type Annotation = {
  type: 'arrow' | 'circle' | 'rect' | 'zone' | 'label';
  x1: number;
  y1: number;
  x2?: number;
  y2?: number;
  r?: number;
  w?: number;
  h?: number;
  color?: string;
  text?: string;
};

type Chapter = {
  time: number;
  end_time?: number;
  title: string;
  severity?: 'good' | 'warn' | 'critical' | 'info';
  note: string;
  annotations?: Annotation[];
};

type CoachingBundle = {
  summary?: string;
  chapters?: Chapter[];
  diagram?: { title: string; subtitle?: string; svg: string; legend?: string[] } | null;
  updatedAt?: string;
};

type MatchSummary = {
  id: string;
  source: string;
  startedMs: number;
  startedAt: string;
  mapName: string;
  matchConfig: string;
  gameMode: string;
  outcome: 'win' | 'loss' | 'incomplete' | 'unknown';
  duration_s: number;
  localPlayer: any;
  players: any[];
  allies: any[];
  enemies: any[];
  economyType: string;
  kpis: any;
  autoFlags: any[];
  fightsCount: number;
  hasVideo: boolean;
  video: any;
  videoOffset_s: number;
  hasCoaching: boolean;
  coachingChaptersCount: number;
};

type FullReplay = MatchSummary & {
  streamUrl: string | null;
  telemetry: any;
  coaching: CoachingBundle | null;
  artifacts: any;
  kbStatus?: {
    status: 'up_to_date' | 'outdated_patch' | 'stale_date';
    isOutdated: boolean;
    matchVersion?: string;
    kbVersion?: string;
    kbGameVersion?: string;
    kbPatchLabel?: string;
    kbUpdatedAt?: string;
    message?: string;
  };
};

const state = {
  mode: 'browser' as 'mcp' | 'browser',
  httpBase: (window.__STUDIO_HTTP_BASE__ && !window.__STUDIO_HTTP_BASE__.includes('PLACEHOLDER'))
    ? window.__STUDIO_HTTP_BASE__
    : (window.location.origin.startsWith('http') ? window.location.origin : 'http://127.0.0.1:17420'),
  canSendMessage: false,
  canUpdateContext: false,
  mcpRelayOnline: false,
  canCreateConv: false,
  topView: 'history' as 'history' | 'match' | 'settings',
  matchTab: 'stats' as 'stats' | 'graphs' | 'replay' | 'diagram',
  historyFilter: 'all' as string,
  buildFilter: 'all' as string,
  profile: null as any,
  matches: [] as MatchSummary[],
  config: null as any,
  current: null as FullReplay | null,
  syncOffset: 72,
  askMode: 'frame' as 'frame' | 'clip',
  clipStart: null as number | null,
  clipEnd: null as number | null,
  questionText: '',
  showAnnotations: true,
  activeChapterIdx: -1,
  currentVideoTime: 0,
  playbackRate: 1,
  toast: '' as string,
  busyMsg: '' as string,
  lastPrepared: null as any,
  lastWebPack: null as any,
  showImportBox: false,
  importText: '',
  ocrScan: null as any,
};

let mcpApp: App | null = null;
let toastTimer: any = null;

function fmt(sec: number | null | undefined): string {
  if (sec === null || sec === undefined || Number.isNaN(sec)) return '--:--';
  const s = Math.max(0, Math.round(sec));
  const m = Math.floor(s / 60);
  const r = s % 60;
  return `${String(m).padStart(2, '0')}:${String(r).padStart(2, '0')}`;
}

function esc(str: any): string {
  return String(str ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function showToast(msg: string) {
  state.toast = msg;
  renderToast();
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    state.toast = '';
    renderToast();
  }, 4000);
}

function renderToast() {
  const el = document.getElementById('toast-box');
  if (!el) return;
  if (!state.toast) {
    el.style.display = 'none';
  } else {
    el.style.display = 'block';
    el.textContent = state.toast;
  }
}

async function callBackend(toolName: string, args: Record<string, any> = {}): Promise<any> {
  if (state.mode === 'mcp' && mcpApp) {
    const res: any = await mcpApp.callServerTool({ name: toolName, arguments: args });
    return res?.structuredContent ?? res;
  }
  // Universal browser REST fallback
  const base = state.httpBase;
  if (toolName === 'app_get_catalog') {
    const [r1, r2] = await Promise.all([
      fetch(`${base}/api/replays`).then((r) => r.json()),
      fetch(`${base}/api/config`).then((r) => r.json()),
    ]);
    return { ...r1, config: r2 };
  }
  if (toolName === 'app_load_replay') {
    return fetch(`${base}/api/replay?id=${encodeURIComponent(args.replay_id)}`).then((r) => r.json());
  }
  if (toolName === 'app_prepare_question') {
    return fetch(`${base}/api/prepare-question`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(args),
    }).then((r) => r.json());
  }
  if (toolName === 'app_save_config') {
    return fetch(`${base}/api/config`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(args),
    }).then((r) => r.json());
  }
  if (toolName === 'app_export_web_pack') {
    return fetch(`${base}/api/export-web-pack`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(args),
    }).then((r) => r.json());
  }
  if (toolName === 'app_import_coaching') {
    return fetch(`${base}/api/import-coaching`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(args),
    }).then((r) => r.json());
  }
  if (toolName === 'app_open_folder') {
    return fetch(`${base}/api/open-folder`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(args),
    }).then((r) => r.json());
  }
  if (toolName === 'app_set_outcome') {
    return fetch(`${base}/api/set-outcome`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(args),
    }).then((r) => r.json());
  }
  throw new Error(`Unknown backend tool ${toolName}`);
}

async function refreshCatalog() {
  const data = await callBackend('app_get_catalog');
  if (data?.httpBase) state.httpBase = data.httpBase;
  if (typeof data?.mcpRelayOnline === 'boolean') state.mcpRelayOnline = data.mcpRelayOnline;
  if (typeof data?.canCreateConv === 'boolean') state.canCreateConv = data.canCreateConv;
  if (data?.ocrScan) state.ocrScan = data.ocrScan;
  state.profile = data?.profile || null;
  state.matches = data?.matches || [];
  state.config = data?.config || null;
  render();
}

async function openMatch(replayId: string, tab: 'stats' | 'graphs' | 'replay' | 'diagram' = 'stats', seekSec?: number | null) {
  state.busyMsg = 'Chargement du match...';
  render();
  try {
    const full = await callBackend('app_load_replay', { replay_id: replayId });
    if (full?.error) {
      showToast('Replay introuvable');
      state.busyMsg = '';
      render();
      return;
    }
    state.current = full;
    state.syncOffset = full.videoOffset_s ?? 72;
    state.topView = 'match';
    state.matchTab = tab;
    state.clipStart = null;
    state.clipEnd = null;
    state.activeChapterIdx = -1;
    state.lastPrepared = null;
    state.lastWebPack = null;
    state.showImportBox = false;
    state.busyMsg = '';
    render();
    if (typeof seekSec === 'number' && tab === 'replay') {
      setTimeout(() => seekVideo(seekSec), 180);
    }
  } catch (err: any) {
    state.busyMsg = '';
    showToast(`Erreur: ${err?.message || err}`);
    render();
  }
}

function handleAgentCommand(cmd: any) {
  if (!cmd) return;
  if (cmd.httpBase) state.httpBase = cmd.httpBase;
  if (cmd.action === 'present_coaching' && cmd.replayId) {
    const targetTab = cmd.tab || (cmd.coaching?.chapters?.length ? 'replay' : 'diagram');
    openMatch(cmd.replayId, targetTab, cmd.seekSeconds).then(() => {
      if (state.current && cmd.coaching) {
        state.current.coaching = cmd.coaching;
        state.current.hasCoaching = true;
        render();
        if (typeof cmd.seekSeconds === 'number') setTimeout(() => seekVideo(cmd.seekSeconds), 200);
      }
      showToast('✨ Coaching visuel mis à jour par ton agent !');
    });
  } else if (cmd.action === 'open') {
    refreshCatalog().then(() => {
      if (cmd.replayId && cmd.tab && cmd.tab !== 'history') {
        openMatch(cmd.replayId, cmd.tab, cmd.seekSeconds);
      }
    });
  }
}

function seekVideo(sec: number) {
  const v = document.getElementById('studio-video') as HTMLVideoElement | null;
  if (!v) return;
  const clamped = Math.max(0, sec);
  const doSeek = () => {
    v.currentTime = clamped;
    state.currentVideoTime = clamped;
    updateOverlayAndReadout();
  };
  if (v.readyState >= 1) doSeek();
  else v.addEventListener('loadedmetadata', doSeek, { once: true });
}

function getActiveChapter(t: number): { idx: number; chapter: Chapter | null } {
  const chapters = state.current?.coaching?.chapters || [];
  for (let i = 0; i < chapters.length; i++) {
    const c = chapters[i];
    const end = c.end_time ?? c.time + 12;
    if (t >= c.time - 0.5 && t <= end) return { idx: i, chapter: c };
  }
  return { idx: -1, chapter: null };
}

function renderAnnotationSvg(annotations: Annotation[]): string {
  if (!annotations || !annotations.length) return '';
  const defs = `<defs>
    ${annotations.map((a, i) => {
      const col = a.color || '#10b981';
      return `<marker id="arr-${i}" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="4.5" markerHeight="4.5" orient="auto-start-reverse">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="${esc(col)}" />
      </marker>`;
    }).join('')}
  </defs>`;

  const shapes = annotations.map((a, i) => {
    const col = a.color || '#10b981';
    const labelHtml = a.text
      ? `<g transform="translate(${a.type === 'arrow' && a.x2 !== undefined ? (a.x1 + a.x2) / 2 : a.x1}, ${Math.max(5, (a.type === 'arrow' && a.y2 !== undefined ? (a.y1 + a.y2) / 2 : a.y1) - (a.r || 3) - 1.5)})">
           <rect x="-12" y="-3.2" width="24" height="4.4" rx="1.2" fill="rgba(9,13,24,0.88)" stroke="${esc(col)}" stroke-width="0.35"/>
           <text x="0" y="-0.3" text-anchor="middle" fill="#f8fafc" font-size="2.3" font-weight="700" font-family="system-ui,sans-serif">${esc(a.text)}</text>
         </g>`
      : '';
    if (a.type === 'arrow') {
      return `<line x1="${a.x1}" y1="${a.y1}" x2="${a.x2 ?? a.x1 + 10}" y2="${a.y2 ?? a.y1}" stroke="${esc(col)}" stroke-width="0.85" marker-end="url(#arr-${i})" stroke-linecap="round"/>${labelHtml}`;
    }
    if (a.type === 'circle') {
      return `<circle cx="${a.x1}" cy="${a.y1}" r="${a.r ?? 6}" fill="none" stroke="${esc(col)}" stroke-width="0.75" stroke-dasharray="2 1"/>${labelHtml}`;
    }
    if (a.type === 'zone') {
      return `<circle cx="${a.x1}" cy="${a.y1}" r="${a.r ?? 10}" fill="${esc(col)}" fill-opacity="0.22" stroke="${esc(col)}" stroke-width="0.6"/>${labelHtml}`;
    }
    if (a.type === 'rect') {
      return `<rect x="${a.x1}" y="${a.y1}" width="${a.w ?? 14}" height="${a.h ?? 10}" rx="1" fill="${esc(col)}" fill-opacity="0.16" stroke="${esc(col)}" stroke-width="0.65"/>${labelHtml}`;
    }
    return `<g transform="translate(${a.x1}, ${a.y1})">
      <rect x="-13" y="-2.8" width="26" height="4.8" rx="1.2" fill="rgba(9,13,24,0.9)" stroke="${esc(col)}" stroke-width="0.4"/>
      <text x="0" y="0.3" text-anchor="middle" fill="#f8fafc" font-size="2.3" font-weight="700" font-family="system-ui,sans-serif">${esc(a.text || '')}</text>
    </g>`;
  }).join('');

  return `${defs}${shapes}`;
}

function updateOverlayAndReadout() {
  const v = document.getElementById('studio-video') as HTMLVideoElement | null;
  if (!v) return;
  const t = v.currentTime || 0;
  state.currentVideoTime = t;
  const timeEl = document.getElementById('video-time-readout');
  if (timeEl) {
    const gameT = Math.max(0, t - state.syncOffset);
    timeEl.textContent = `Vidéo ${fmt(t)}  •  Jeu ~${fmt(gameT)}`;
  }

  const svgEl = document.getElementById('annotation-svg');
  const bannerEl = document.getElementById('active-chapter-banner');
  const { idx, chapter } = getActiveChapter(t);
  if (svgEl) {
    svgEl.innerHTML = state.showAnnotations && chapter?.annotations?.length
      ? renderAnnotationSvg(chapter.annotations)
      : '';
  }
  if (bannerEl) {
    if (state.showAnnotations && chapter) {
      bannerEl.style.display = 'flex';
      bannerEl.innerHTML = `<span class="sev-dot sev-${esc(chapter.severity || 'info')}"></span><div><b>${esc(chapter.title)}</b> — ${esc(chapter.note)}</div>`;
    } else {
      bannerEl.style.display = 'none';
    }
  }
  if (idx !== state.activeChapterIdx) {
    state.activeChapterIdx = idx;
    document.querySelectorAll('.chapter-item').forEach((el, i) => {
      el.classList.toggle('active', i === idx);
    });
  }
}

async function sendToAgent(actionType: 'send' | 'attach' | 'copy', modeOverride?: 'frame' | 'clip' | 'debrief') {
  if (!state.current) return;
  const mode = modeOverride || state.askMode;
  const v = document.getElementById('studio-video') as HTMLVideoElement | null;
  const nowT = v ? v.currentTime : state.currentVideoTime;
  const startS = mode === 'clip' ? (state.clipStart ?? Math.max(0, nowT - 15)) : nowT;
  const endS = mode === 'clip' ? (state.clipEnd ?? startS + 30) : nowT;

  if (mode === 'clip' && endS <= startS + 2) {
    showToast('Place un Flag Fin après le Flag Début (min 3s) !');
    return;
  }

  state.busyMsg = mode === 'clip' ? 'Découpe du clip vidéo (ffmpeg)...' : mode === 'frame' ? 'Extraction frame native + HUD...' : 'Préparation du debrief...';
  render();

  try {
    const qInput = document.getElementById('question-input') as HTMLInputElement | null;
    const question = qInput ? qInput.value : state.questionText;
    const prepared = await callBackend('app_prepare_question', {
      replayId: state.current.id,
      mode,
      at_s: nowT,
      start_s: startS,
      end_s: endS,
      question,
    });
    state.lastPrepared = prepared;
    state.busyMsg = '';

    if (actionType === 'send' && state.mode === 'mcp' && mcpApp && state.canSendMessage) {
      await mcpApp.sendMessage({
        role: 'user',
        content: [{ type: 'text', text: prepared.prompt }],
      });
      showToast('🚀 Envoyé directement à ton agent !');
    } else if (actionType === 'send' && state.mode === 'browser') {
      const rel = await fetch(`${state.httpBase}/api/relay-to-agent`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ prompt: prepared.prompt, replayId: state.current.id, mode }),
      }).then((r) => r.json());
      if (rel?.relayed && rel?.mode === 'created_new_conv') {
        showToast('🆕 Nouvelle conv "DoW4 Replay Coach" créée dans Antigravity !');
      } else if (rel?.relayed) {
        showToast('🔗 Envoyé dans ta conv Antigravity existante !');
      } else if (rel?.mode === 'existing_conv_closed') {
        await copyTextFallback(prepared.prompt);
        showToast('📌 Ta conv "DoW4 Replay Coach" existe déjà : rouvre-la dans Antigravity (prompt copié) !');
      } else {
        await copyTextFallback(prepared.prompt);
        showToast('📋 Panneau Antigravity fermé : prompt copié → Ctrl+V !');
      }
    } else if (actionType === 'attach' && state.mode === 'mcp' && mcpApp && state.canUpdateContext) {
      await mcpApp.updateModelContext({
        content: [
          {
            type: 'text',
            text: prepared.prompt,
            _meta: { 'com.google.antigravity/ui': { label: `DoW4 ${mode === 'clip' ? `Clip ${fmt(startS)}-${fmt(endS)}` : `Frame ${fmt(nowT)}`}` } },
          } as any,
        ],
      });
      showToast('📎 Attaché en pilule à ton prochain message !');
    } else {
      await navigator.clipboard?.writeText(prepared.prompt).catch(() => {});
      showToast('📋 Prompt + chemin du fichier copiés dans le presse-papiers !');
    }
    render();
  } catch (err: any) {
    state.busyMsg = '';
    showToast(`Erreur: ${err?.message || err}`);
    render();
  }
}

async function copyTextFallback(text: string): Promise<boolean> {
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch {}
  try {
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.style.position = 'fixed';
    ta.style.opacity = '0';
    document.body.appendChild(ta);
    ta.select();
    const ok = document.execCommand('copy');
    document.body.removeChild(ta);
    return ok;
  } catch {
    return false;
  }
}

async function exportWebPack(modeOverride?: 'frame' | 'clip' | 'debrief') {
  if (!state.current) return;
  const mode = modeOverride || state.askMode;
  const v = document.getElementById('studio-video') as HTMLVideoElement | null;
  const nowT = v ? v.currentTime : state.currentVideoTime;
  const startS = mode === 'clip' ? (state.clipStart ?? Math.max(0, nowT - 15)) : nowT;
  const endS = mode === 'clip' ? (state.clipEnd ?? startS + 30) : nowT;

  if (mode === 'clip' && endS <= startS + 2) {
    showToast('Place un Flag Fin après le Flag Début (min 3s) !');
    return;
  }

  state.busyMsg = mode === 'debrief'
    ? 'Génération du Pack Web 1-clic (HUD + top 3 fights + prompt complet)...'
    : mode === 'clip'
    ? 'Découpe du clip + préparation du Pack Web 1-clic...'
    : 'Extraction frame native + préparation du Pack Web 1-clic...';
  render();

  try {
    const qInput = document.getElementById('question-input') as HTMLInputElement | null;
    const question = qInput ? qInput.value : state.questionText;
    const res = await callBackend('app_export_web_pack', {
      replayId: state.current.id,
      mode,
      at_s: nowT,
      start_s: startS,
      end_s: endS,
      question,
      syncOffset: state.syncOffset,
      openFolder: true,
      copyClipboard: true,
    });
    if (res?.error) throw new Error(res.error);
    state.lastWebPack = res;
    state.busyMsg = '';
    if (!res.copiedToClipboard && res.prompt) {
      await copyTextFallback(res.prompt);
    }
    const nFiles = (res.files || []).length;
    showToast(`🌐 Pack prêt ! Prompt copié + dossier ouvert (${nFiles} fichier${nFiles > 1 ? 's' : ''}) → Ctrl+V & glisse dans Gemini/ChatGPT !`);
    render();
  } catch (err: any) {
    state.busyMsg = '';
    showToast(`Erreur Pack Web : ${err?.message || err}`);
    render();
  }
}

async function importAiCoaching() {
  if (!state.current) return;
  const ta = document.getElementById('import-coaching-ta') as HTMLTextAreaElement | null;
  const rawText = ta ? ta.value : state.importText;
  if (!rawText.trim()) {
    showToast('Colle d\'abord la réponse de Gemini / ChatGPT !');
    return;
  }
  state.busyMsg = 'Import du coaching IA dans le Studio...';
  render();
  try {
    const res = await callBackend('app_import_coaching', {
      replayId: state.current.id,
      rawText,
    });
    if (res?.error) throw new Error(res.error);
    state.busyMsg = '';
    state.showImportBox = false;
    state.importText = '';
    if (res?.coaching && state.current) {
      state.current.coaching = res.coaching;
      state.current.hasCoaching = true;
      state.matchTab = res.tab || 'replay';
      render();
      if (typeof res.seekSeconds === 'number' && state.matchTab === 'replay') {
        setTimeout(() => seekVideo(res.seekSeconds), 180);
      }
      showToast(`✨ Importé ! ${res.coaching.chapters?.length || 0} chapitre(s)${res.coaching.diagram ? ' + schéma tactique' : ''} !`);
    }
  } catch (err: any) {
    state.busyMsg = '';
    showToast(`Erreur import : ${err?.message || err}`);
    render();
  }
}

// --- SVG Charts ---
function renderResourceChart(full: FullReplay): string {
  const curve = full.telemetry?.curve || [];
  if (curve.length < 2) return `<div class="empty-msg">Aucune courbe télémétrie disponible pour ce replay.</div>`;

  const isNec = full.economyType === 'necrons';
  const W = 740;
  const H = 200;
  const padL = 44;
  const padR = 16;
  const padT = 18;
  const padB = 26;
  const pw = W - padL - padR;
  const ph = H - padT - padB;

  const maxT = Math.max(60, curve[curve.length - 1].t);
  const vals = curve.map((p: any) => (isNec ? p.dom : p.req));
  const threshold = isNec ? 70 : 650;
  const maxY = Math.max(threshold * 1.35, ...vals, 10);

  const sx = (t: number) => padL + (t / maxT) * pw;
  const sy = (v: number) => padT + ph - (v / maxY) * ph;

  const pts = curve.map((p: any) => `${sx(p.t).toFixed(1)},${sy(isNec ? p.dom : p.req).toFixed(1)}`).join(' ');
  const areaPts = `${sx(curve[0].t).toFixed(1)},${sy(0).toFixed(1)} ${pts} ${sx(curve[curve.length - 1].t).toFixed(1)},${sy(0).toFixed(1)}`;

  // Secondary power curve for non-Necrons
  let powLine = '';
  if (!isNec) {
    const maxP = Math.max(100, ...curve.map((p: any) => p.pow));
    const syP = (v: number) => padT + ph - (v / maxP) * ph;
    const pPts = curve.map((p: any) => `${sx(p.t).toFixed(1)},${syP(p.pow).toFixed(1)}`).join(' ');
    powLine = `<polyline fill="none" stroke="#38bdf8" stroke-width="1.6" stroke-dasharray="3 2" points="${pPts}"/>`;
  }

  // Fight bands
  const fightBands = (full.telemetry?.fights || []).map((f: any) => {
    const x1 = sx(f.gameStart_s);
    const x2 = sx(f.gameEnd_s);
    const col = f.severity === 'critical' ? 'rgba(239,68,68,0.22)' : 'rgba(245,158,11,0.16)';
    return `<rect x="${x1.toFixed(1)}" y="${padT}" width="${Math.max(4, x2 - x1).toFixed(1)}" height="${ph}" fill="${col}"/>`;
  }).join('');

  // Citadel markers
  const cit = full.kpis?.citadelTimings || {};
  const citMarks = (['II', 'III', 'IV'] as const)
    .filter((k) => cit[k] !== null && cit[k] !== undefined)
    .map((k) => {
      const x = sx(cit[k]);
      return `<line x1="${x.toFixed(1)}" y1="${padT}" x2="${x.toFixed(1)}" y2="${padT + ph}" stroke="#a78bfa" stroke-width="1.2" stroke-dasharray="3 2"/>
        <text x="${x.toFixed(1)}" y="${padT - 4}" text-anchor="middle" fill="#c4b5fd" font-size="10" font-weight="700">Cit ${k}</text>`;
    }).join('');

  const dangerY = sy(threshold);
  const ticks = [0, 0.25, 0.5, 0.75, 1].map((frac) => {
    const t = Math.round(maxT * frac);
    return `<text x="${sx(t).toFixed(1)}" y="${H - 6}" text-anchor="middle" fill="#94a3b8" font-size="10">${fmt(t)}</text>`;
  }).join('');

  return `<svg viewBox="0 0 ${W} ${H}" class="chart-svg">
    <rect x="${padL}" y="${padT}" width="${pw}" height="${Math.max(0, dangerY - padT)}" fill="rgba(239,68,68,0.09)"/>
    <line x1="${padL}" y1="${dangerY.toFixed(1)}" x2="${W - padR}" y2="${dangerY.toFixed(1)}" stroke="rgba(239,68,68,0.55)" stroke-dasharray="4 3" stroke-width="1"/>
    <text x="${W - padR - 4}" y="${(dangerY - 4).toFixed(1)}" text-anchor="end" fill="#fca5a5" font-size="10">Zone Banking (${threshold})</text>
    ${fightBands}
    ${citMarks}
    <polygon fill="${isNec ? 'rgba(16,185,129,0.22)' : 'rgba(59,130,246,0.20)'}" points="${areaPts}"/>
    <polyline fill="none" stroke="${isNec ? '#10b981' : '#3b82f6'}" stroke-width="2.2" points="${pts}"/>
    ${powLine}
    <text x="6" y="${padT + 10}" fill="#94a3b8" font-size="10">${Math.round(maxY)}</text>
    <text x="6" y="${padT + ph}" fill="#94a3b8" font-size="10">0</text>
    ${ticks}
  </svg>`;
}

function renderIncomeChart(full: FullReplay): string {
  const curve = full.telemetry?.curve || [];
  if (curve.length < 2) return '';
  const isNec = full.economyType === 'necrons';
  const W = 740;
  const H = 160;
  const padL = 44;
  const padR = 16;
  const padT = 16;
  const padB = 24;
  const pw = W - padL - padR;
  const ph = H - padT - padB;
  const maxT = Math.max(60, curve[curve.length - 1].t);
  const incVals = curve.map((p: any) => (isNec ? p.domRate : p.reqRate));
  const spVals = curve.map((p: any) => (isNec ? p.domSpentRate : p.reqSpentRate));
  const maxY = Math.max(isNec ? 90 : 600, ...incVals, ...spVals, 10);

  const sx = (t: number) => padL + (t / maxT) * pw;
  const sy = (v: number) => padT + ph - (Math.min(v, maxY) / maxY) * ph;

  const incPts = curve.map((p: any) => `${sx(p.t).toFixed(1)},${sy(isNec ? p.domRate : p.reqRate).toFixed(1)}`).join(' ');
  const spPts = curve.map((p: any) => `${sx(p.t).toFixed(1)},${sy(isNec ? p.domSpentRate : p.reqSpentRate).toFixed(1)}`).join(' ');
  const ticks = [0, 0.25, 0.5, 0.75, 1].map((frac) => {
    const t = Math.round(maxT * frac);
    return `<text x="${sx(t).toFixed(1)}" y="${H - 5}" text-anchor="middle" fill="#94a3b8" font-size="10">${fmt(t)}</text>`;
  }).join('');

  return `<svg viewBox="0 0 ${W} ${H}" class="chart-svg">
    <polyline fill="none" stroke="#f59e0b" stroke-width="1.6" opacity="0.7" points="${spPts}"/>
    <polyline fill="none" stroke="#34d399" stroke-width="2.2" points="${incPts}"/>
    <text x="6" y="${padT + 10}" fill="#94a3b8" font-size="10">${Math.round(maxY)}/m</text>
    <text x="6" y="${padT + ph}" fill="#94a3b8" font-size="10">0</text>
    ${ticks}
  </svg>`;
}

const DEFAULT_TACTICAL_SVG = `<svg viewBox="0 0 800 420" xmlns="http://www.w3.org/2000/svg" style="width:100%;height:auto;background:#0b1220;border-radius:10px">
  <defs>
    <marker id="darr" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
      <path d="M 0 1 L 10 5 L 0 9 z" fill="#10b981"/>
    </marker>
    <marker id="rarr" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
      <path d="M 0 1 L 10 5 L 0 9 z" fill="#ef4444"/>
    </marker>
  </defs>
  <rect x="20" y="20" width="760" height="380" rx="14" fill="#0f172a" stroke="#1e293b" stroke-width="2"/>
  <ellipse cx="260" cy="230" rx="220" ry="145" fill="rgba(16,185,129,0.12)" stroke="#10b981" stroke-dasharray="6 4" stroke-width="2"/>
  <text x="115" y="110" fill="#6ee7b7" font-size="13" font-weight="700" font-family="system-ui">MATRICE ÉNERGÉTIQUE (-20% renfort + regen)</text>
  <rect x="60" y="205" width="76" height="50" rx="8" fill="#064e3b" stroke="#34d399" stroke-width="2"/>
  <text x="98" y="234" text-anchor="middle" fill="#ecfdf5" font-size="12" font-weight="800" font-family="system-ui">CITADELLE</text>
  <circle cx="290" cy="185" r="24" fill="#065f46" stroke="#34d399" stroke-width="2"/>
  <circle cx="290" cy="245" r="24" fill="#065f46" stroke="#34d399" stroke-width="2"/>
  <text x="290" y="189" text-anchor="middle" fill="#fff" font-size="11" font-weight="700">PYLÔNE</text>
  <text x="290" y="249" text-anchor="middle" fill="#fff" font-size="11" font-weight="700">PYLÔNE</text>
  <text x="290" y="290" text-anchor="middle" fill="#a7f3d0" font-size="11" font-weight="700">2x EMPILÉS</text>
  <rect x="380" y="150" width="125" height="145" rx="12" fill="rgba(16,185,129,0.18)" stroke="#10b981" stroke-width="2"/>
  <text x="442" y="178" text-anchor="middle" fill="#6ee7b7" font-size="13" font-weight="800">[1] FRONTLINE</text>
  <text x="442" y="206" text-anchor="middle" fill="#f8fafc" font-size="12">Spectres Canopteks</text>
  <text x="442" y="226" text-anchor="middle" fill="#cbd5e1" font-size="11">(Hyperphase à 30% PV)</text>
  <text x="442" y="254" text-anchor="middle" fill="#f8fafc" font-size="12">+ Chrono / Guerriers</text>
  <rect x="175" y="135" width="95" height="175" rx="10" fill="rgba(56,189,248,0.14)" stroke="#38bdf8" stroke-width="2"/>
  <text x="222" y="162" text-anchor="middle" fill="#7dd3fc" font-size="12" font-weight="800">[2] DPS</text>
  <text x="222" y="192" text-anchor="middle" fill="#f8fafc" font-size="11">3x Traqueurs</text>
  <text x="222" y="212" text-anchor="middle" fill="#94a3b8" font-size="10">(Portée 90, écartés!)</text>
  <text x="222" y="248" text-anchor="middle" fill="#f8fafc" font-size="11">Lokhusts</text>
  <text x="222" y="266" text-anchor="middle" fill="#fde68a" font-size="10">Gauss Destructor</text>
  <rect x="595" y="150" width="150" height="145" rx="12" fill="rgba(239,68,68,0.15)" stroke="#ef4444" stroke-width="2"/>
  <text x="670" y="182" text-anchor="middle" fill="#fca5a5" font-size="13" font-weight="800">ARMÉE ENNEMIE</text>
  <text x="670" y="210" text-anchor="middle" fill="#f8fafc" font-size="11">Outriders / Tanks /</text>
  <text x="670" y="228" text-anchor="middle" fill="#f8fafc" font-size="11">Beast Snaggas / Breachers</text>
  <text x="670" y="260" text-anchor="middle" fill="#fecaca" font-size="11">Si [1] meurt → [2] recule!</text>
  <line x1="510" y1="220" x2="588" y2="220" stroke="#10b981" stroke-width="3" marker-end="url(#darr)"/>
  <line x1="590" y1="185" x2="515" y2="185" stroke="#ef4444" stroke-width="2.5" stroke-dasharray="5 3" marker-end="url(#rarr)"/>
</svg>`;

// --- Views ---
function renderHistoryView(): string {
  const p = state.profile || { totalTracked: 0, ratedMatches: 0, wins: 0, losses: 0, winrate: 0, byMode: {}, byEnemyFaction: {} };
  const filtered = state.matches.filter((m) => {
    if (state.historyFilter === '1v1') return m.matchConfig === '1v1';
    if (state.historyFilter === '2v2') return m.matchConfig === '2v2';
    if (state.historyFilter === 'win') return m.outcome === 'win';
    if (state.historyFilter === 'loss') return m.outcome === 'loss';
    if (state.historyFilter === 'video') return m.hasVideo;
    if (state.historyFilter === 'coached') return m.hasCoaching;
    return true;
  });

  const modePills = Object.entries(p.byMode || {}).map(([k, v]: any) => {
    const wr = v.total ? Math.round((v.wins / v.total) * 100) : 0;
    return `<div class="mini-kpi"><span>${esc(k)}</span><b>${wr}%</b><small>${v.wins}V-${v.total - v.wins}D</small></div>`;
  }).join('');

  const facPills = Object.entries(p.byEnemyFaction || {}).map(([name, v]: any) => {
    const wr = v.total ? Math.round((v.wins / v.total) * 100) : 0;
    return `<span class="fac-chip"><i style="background:${esc(v.color)}"></i>vs ${esc(name)}: <b>${wr}%</b> (${v.wins}/${v.total})</span>`;
  }).join('');

  const cards = filtered.length
    ? filtered.map((m) => {
        const cls = m.outcome === 'win' ? 'mc-win' : m.outcome === 'loss' ? 'mc-loss' : 'mc-neutral';
        const outcomeLabel = m.outcome === 'win' ? 'VICTOIRE' : m.outcome === 'loss' ? 'DÉFAITE' : 'REPLAY';
        const localFac = m.localPlayer
          ? `<span class="tag-fac" style="border-color:${esc(m.localPlayer.factionColor)}">${esc(m.localPlayer.factionShort)}${m.localPlayer.heroName ? ' • ' + esc(m.localPlayer.heroName) : ''}</span>`
          : `<span class="tag-fac">Vidéo seule</span>`;
        const enemiesStr = (m.enemies || []).length
          ? `vs ${m.enemies.map((e) => esc(e.factionShort)).join(' + ')}`
          : '';
        const t2Val = m.kpis?.techTimings?.T2 ?? m.kpis?.citadelTimings?.II;
        const t3Val = m.kpis?.techTimings?.T3 ?? m.kpis?.citadelTimings?.III;
        const isNec = m.economyType === 'necrons';
        const citStr = t2Val
          ? `${isNec ? 'Cit II' : 'T2'} ${fmt(t2Val)}${t3Val ? ` • ${isNec ? 'III' : 'T3'} ${fmt(t3Val)}` : ''}`
          : '';
        const kdStr = m.kpis ? `${m.kpis.unitsProduced} prod • ${m.kpis.unitsLost} pertes` : '';

        return `<div class="match-card ${cls}" data-open-match="${esc(m.id)}">
          <div class="mc-left">
            <div class="mc-outcome">${outcomeLabel}</div>
            <div class="mc-mode">${esc(m.matchConfig)} • ${fmt(m.duration_s)}</div>
            <div class="mc-date">${esc(m.startedAt || '')}</div>
          </div>
          <div class="mc-mid">
            <div class="mc-map">${esc(m.mapName)} <span class="mc-gmode">${esc(m.gameMode)}</span></div>
            <div class="mc-rosters">${localFac} <span class="mc-vs">${enemiesStr}</span></div>
            <div class="mc-sub">${[kdStr, citStr].filter(Boolean).join('  •  ')}</div>
          </div>
          <div class="mc-right">
            ${m.source === 'video-only' ? `
              <div class="wl-toggle" title="Marquer Victoire / Défaite pour le Winrate">
                <button class="wl-btn wl-w ${m.outcome === 'win' ? 'active' : ''}" data-set-wl="${esc(m.id)}" data-wl="${m.outcome === 'win' ? 'unknown' : 'win'}">V</button>
                <button class="wl-btn wl-l ${m.outcome === 'loss' ? 'active' : ''}" data-set-wl="${esc(m.id)}" data-wl="${m.outcome === 'loss' ? 'unknown' : 'loss'}">D</button>
              </div>
            ` : ''}
            ${m.fightsCount ? `<span class="badge badge-fight">⚔️ ${m.fightsCount} fights</span>` : ''}
            ${m.hasVideo ? `<span class="badge badge-vid">📹 Vidéo</span>` : `<span class="badge badge-dim">Télémétrie</span>`}
            ${m.hasCoaching ? `<span class="badge badge-coach">✨ ${m.coachingChaptersCount} notes</span>` : ''}
          </div>
        </div>`;
      }).join('')
    : `<div class="empty-msg">Aucun match trouvé avec ce filtre. Vérifie tes dossiers vidéos dans ⚙️ Paramètres.</div>`;

  return `
    <div class="profile-bar">
      <div class="wr-box">
        <div class="wr-val">${p.winrate}%</div>
        <div class="wr-sub">${p.wins}V – ${p.losses}D ${p.streak >= 2 ? `• ${p.streakType === 'win' ? '🔥' : '❄️'} ${p.streak}${p.streakType === 'win' ? 'W' : 'L'}` : ''}</div>
      </div>
      <div class="kpi-strip">
        ${modePills}
        ${(p.avgTechT2_s || p.avgCitadelII_s) ? `<div class="mini-kpi"><span>Moy T2</span><b>${fmt(p.avgTechT2_s || p.avgCitadelII_s)}</b></div>` : ''}
        ${(p.avgTechT3_s || p.avgCitadelIII_s) ? `<div class="mini-kpi"><span>Moy T3</span><b>${fmt(p.avgTechT3_s || p.avgCitadelIII_s)}</b></div>` : ''}
        <div class="mini-kpi"><span>Replays</span><b>${p.totalTracked}</b></div>
      </div>
    </div>
    ${facPills ? `<div class="fac-row">${facPills}</div>` : ''}
    <div class="filter-bar">
      ${[
        ['all', 'Tous'],
        ['1v1', '1v1'],
        ['2v2', '2v2'],
        ['win', 'Victoires'],
        ['loss', 'Défaites'],
        ['video', 'Avec Vidéo'],
        ['coached', '✨ Coachées'],
      ].map(([k, l]) => `<button class="pill-btn ${state.historyFilter === k ? 'active' : ''}" data-filter="${k}">${l}</button>`).join('')}
    </div>
    <div class="match-list">${cards}</div>
  `;
}

function renderMatchStatsTab(full: FullReplay): string {
  const k = full.kpis;
  const team1 = (full.players || []).filter((p) => p.team === '1');
  const team2 = (full.players || []).filter((p) => p.team === '2');

  const renderTeam = (label: string, arr: any[]) => `
    <div class="team-box">
      <div class="team-title">${label}</div>
      ${arr.map((p) => `<div class="player-row ${p.isLocal ? 'is-local' : ''}">
        <span class="fac-dot" style="background:${esc(p.factionColor)}"></span>
        <b>${esc(p.factionName)}</b>
        <span class="muted">${esc(p.heroName || 'Commandant standard')}</span>
        ${p.isLocal ? '<span class="you-tag">TOI</span>' : ''}
        ${p.isAi ? '<span class="ai-tag">IA</span>' : ''}
      </div>`).join('')}
    </div>
  `;

  return `
    ${full.coaching?.summary ? `<div class="coach-summary"><b>✨ Bilan Agent :</b> ${esc(full.coaching.summary)}</div>` : ''}
    ${full.players?.length ? `<div class="teams-grid">${renderTeam('Équipe 1', team1)}${renderTeam('Équipe 2', team2)}</div>` : ''}
    ${k ? `
      <div class="stats-grid">
        <div class="stat-card"><span>Unités produites</span><b>${k.unitsProduced}</b></div>
        <div class="stat-card"><span>Unités perdues</span><b>${k.unitsLost}</b></div>
        <div class="stat-card"><span>Unités tuées</span><b>${k.unitsKilled ?? '—'}</b></div>
        <div class="stat-card"><span>Véhicules détruits</span><b>${k.vehiclesKilled ?? '—'}</b></div>
        <div class="stat-card"><span>Bâtiments bâtis / perdus</span><b>${k.structuresBuilt} / ${k.structuresLost}</b></div>
        <div class="stat-card"><span>Recherches gratuites</span><b>${k.researchesFinished}</b></div>
        <div class="stat-card"><span>Points capturés</span><b>${k.captures}</b></div>
        <div class="stat-card"><span>${full.economyType === 'necrons' ? 'Max Dom en banque' : 'Max Req en banque'}</span><b>${full.economyType === 'necrons' ? k.maxBankDom + ' Dom' : k.maxBankReq + ' Req'}</b></div>
        <div class="stat-card"><span>Temps de banking</span><b>${fmt(k.bankingSeconds)}</b></div>
        <div class="stat-card"><span>Pic Revenu/min</span><b>${full.economyType === 'necrons' ? '+' + k.peakDomRate + '/m' : '+' + k.peakReqRate + '/m'}</b></div>
        ${full.economyType === 'necrons' ? `
          <div class="stat-card"><span>Citadelle II</span><b>${k.citadelTimings?.II ? fmt(k.citadelTimings.II) : '—'}</b></div>
          <div class="stat-card"><span>Citadelle III / IV</span><b>${k.citadelTimings?.III ? fmt(k.citadelTimings.III) : '—'} / ${k.citadelTimings?.IV ? fmt(k.citadelTimings.IV) : '—'}</b></div>
        ` : `
          <div class="stat-card"><span>Tech T2</span><b>${k.techTimings?.T2 ? fmt(k.techTimings.T2) : '—'}</b></div>
          <div class="stat-card"><span>Tech T3</span><b>${k.techTimings?.T3 ? fmt(k.techTimings.T3) : '—'}</b></div>
        `}
      </div>
      <div class="section-title">Diagnostic Macro Automatique (0 token)</div>
      <div class="flags-list">
        ${(full.autoFlags || []).map((f: any) => `<div class="flag-row flag-${esc(f.severity)}"><b>${esc(f.title)}</b><span>${esc(f.detail)}</span></div>`).join('') || '<div class="muted">Aucun flag détecté.</div>'}
      </div>
    ` : `<div class="empty-msg">Ce replay est en mode <b>Vidéo seule</b> (enregistré avant l'archivage télémétrie). Passe sur l'onglet <b>🎬 Replay & Annotations</b> pour le regarder ou envoyer un moment à ton agent !</div>`}
  `;
}

function renderMatchGraphsTab(full: FullReplay): string {
  const fights = full.telemetry?.fights || [];
  const bo = (full.telemetry?.buildOrder || []).filter((e: any) => {
    if (state.buildFilter === 'all') return e.kind !== 'capture';
    return e.kind === state.buildFilter;
  });

  return `
    <div class="chart-card">
      <div class="chart-head">
        <b>${full.economyType === 'necrons' ? 'Domination en banque' : 'Réquisition & Énergie en banque'}</b>
        <span class="muted">Bandes rouges = fights détectés • Lignes violettes = Citadelle</span>
      </div>
      ${renderResourceChart(full)}
    </div>
    <div class="chart-card">
      <div class="chart-head">
        <b>Revenu/min (vert) vs Dépenses/min (orange)</b>
      </div>
      ${renderIncomeChart(full)}
    </div>
    <div class="section-title">⚔️ Fights Auto-Détectés (${fights.length}) — clique pour ouvrir dans le Replay</div>
    <div class="fights-list">
      ${fights.length ? fights.map((f: any) => `
        <button class="fight-pill sev-${esc(f.severity)}" data-jump-fight="${f.gameStart_s}" data-jump-end="${f.gameEnd_s}">
          <span>⚔️ Fight #${f.index} • <b>${fmt(f.gameStart_s)} → ${fmt(f.gameEnd_s)}</b> (${f.duration_s}s)</span>
          <small>${f.unitsLostCount} unité(s) perdue(s), ${f.buildingsLostCount} bât. — ▶ Voir</small>
        </button>
      `).join('') : '<div class="muted">Aucun gros fight détecté dans la télémétrie.</div>'}
    </div>
    <div class="section-title">📜 Build Order & Événements (${bo.length})</div>
    <div class="filter-bar">
      ${[
        ['all', 'Tout (hors caps)'],
        ['unit', 'Unités'],
        ['building', 'Bâtiments'],
        ['upgrade', 'Upgrades'],
        ['research', 'Recherches'],
        ['capture', 'Captures'],
      ].map(([k, l]) => `<button class="pill-btn ${state.buildFilter === k ? 'active' : ''}" data-bo-filter="${k}">${l}</button>`).join('')}
    </div>
    <div class="bo-list">
      ${bo.slice(0, 120).map((e: any) => `<div class="bo-row" data-seek-game="${e.t}">
        <span class="bo-t">${fmt(e.t)}</span>
        <span class="bo-kind kind-${esc(e.kind)}">${esc(e.kind)}</span>
        <span class="bo-name">${esc(e.name)}</span>
      </div>`).join('')}
    </div>
  `;
}

function renderMatchReplayTab(full: FullReplay): string {
  const fights = full.telemetry?.fights || [];
  const chapters = full.coaching?.chapters || [];

  return `
    ${full.streamUrl ? `
      <div class="video-stage">
        <video id="studio-video" src="${esc(full.streamUrl)}" controls preload="metadata" crossorigin="anonymous"></video>
        <svg id="annotation-svg" viewBox="0 0 100 100" preserveAspectRatio="none"></svg>
        <div id="active-chapter-banner" class="chapter-banner" style="display:none"></div>
      </div>

      <div class="video-controls">
        <span id="video-time-readout" class="time-readout">Vidéo ${fmt(state.currentVideoTime)}</span>
        <div class="btn-group">
          <button class="sm-btn" data-step="-5">-5s</button>
          <button class="sm-btn" data-step="-1">-1s</button>
          <button class="sm-btn" data-step="1">+1s</button>
          <button class="sm-btn" data-step="5">+5s</button>
        </div>
        <div class="btn-group">
          ${[0.25, 0.5, 1, 1.5, 2].map((r) => `<button class="sm-btn ${state.playbackRate === r ? 'active' : ''}" data-rate="${r}">${r}x</button>`).join('')}
        </div>
        <label class="toggle-lbl"><input type="checkbox" id="toggle-ann" ${state.showAnnotations ? 'checked' : ''}/> Annotations</label>
        <label class="sync-lbl" title="Décalage entre le début du record NVIDIA et 0:00 en jeu">Sync: <input type="number" id="sync-offset-input" value="${state.syncOffset}" style="width:48px"/>s</label>
      </div>
    ` : `<div class="empty-msg">Aucune vidéo associée à cette télémétrie.</div>`}

    ${(fights.length || chapters.length) ? `
      <div class="markers-strip">
        ${fights.map((f: any) => `<button class="marker-chip m-fight" data-jump-fight="${f.gameStart_s}" data-jump-end="${f.gameEnd_s}">⚔️ F${f.index} ${fmt(f.gameStart_s)}</button>`).join('')}
        ${chapters.map((c: Chapter, i: number) => `<button class="marker-chip m-chap sev-${esc(c.severity || 'info')}" data-jump-chapter="${i}">✨ ${fmt(c.time)} ${esc(c.title)}</button>`).join('')}
      </div>
    ` : ''}

    <div class="ask-panel">
      <div class="ask-top">
        <div class="btn-group">
          <button class="pill-btn ${state.askMode === 'frame' ? 'active' : ''}" data-ask-mode="frame">📸 Frame actuelle</button>
          <button class="pill-btn ${state.askMode === 'clip' ? 'active' : ''}" data-ask-mode="clip">🎬 Segment [Début → Fin]</button>
        </div>
        ${state.askMode === 'clip' ? `
          <div class="clip-flags">
            <button class="sm-btn flag-btn" id="btn-flag-start">[ Début : ${fmt(state.clipStart)}</button>
            <button class="sm-btn flag-btn" id="btn-flag-end">] Fin : ${fmt(state.clipEnd)}</button>
            ${state.clipStart !== null && state.clipEnd !== null ? `<span class="muted">(${Math.max(0, Math.round(state.clipEnd - state.clipStart))}s)</span>` : ''}
          </div>
        ` : ''}
      </div>
      <div class="ask-row">
        <input id="question-input" type="text" value="${esc(state.questionText)}" placeholder="Pose ta question sur ce timing (ex: Pourquoi mes Lokhusts tombent ici ?)..."/>
        ${(state.canSendMessage || state.mcpRelayOnline || state.canCreateConv) ? `<button class="primary-btn" id="btn-ask-send">${state.canSendMessage ? '🚀 Envoyer' : '🔗 Envoyer → Agy'}</button>` : ''}
        ${state.canUpdateContext ? `<button class="sec-btn" id="btn-ask-attach" title="Attacher au prochain message">📎</button>` : ''}
        <button class="web-btn" id="btn-ask-webpack" title="1-clic : extrait le média, copie le prompt complet et ouvre le dossier pour Gemini Web / ChatGPT">🌐 Pack Web</button>
        <button class="sec-btn" id="btn-ask-copy" title="Copier le prompt court pour agent MCP">📋</button>
      </div>
      ${state.lastPrepared?.downloadUrl ? `<div class="prepared-bar">✅ Fichier extrait : <a href="${esc(state.lastPrepared.downloadUrl)}" target="_blank">Ouvrir / Télécharger</a> • Prompt prêt pour ton agent.</div>` : ''}
    </div>

    ${chapters.length ? `
      <div class="section-title">✨ Chapitres Commentés (${chapters.length})</div>
      <div class="chapters-list">
        ${chapters.map((c, i) => `
          <div class="chapter-item ${i === state.activeChapterIdx ? 'active' : ''}" data-jump-chapter="${i}">
            <div class="ch-head">
              <span class="sev-dot sev-${esc(c.severity || 'info')}"></span>
              <span class="ch-time">${fmt(c.time)}${c.end_time ? '–' + fmt(c.end_time) : ''}</span>
              <b>${esc(c.title)}</b>
              ${c.annotations?.length ? `<span class="badge badge-coach">${c.annotations.length} dessins</span>` : ''}
            </div>
            <div class="ch-note">${esc(c.note)}</div>
          </div>
        `).join('')}
      </div>
    ` : ''}
  `;
}

function renderMatchDiagramTab(full: FullReplay): string {
  const d = full.coaching?.diagram;
  if (d?.svg) {
    return `
      <div class="diagram-card">
        <h3>${esc(d.title)}</h3>
        ${d.subtitle ? `<p class="muted">${esc(d.subtitle)}</p>` : ''}
        <div class="diagram-wrap">${d.svg}</div>
        ${d.legend?.length ? `<ul class="diagram-legend">${d.legend.map((l) => `<li>${esc(l)}</li>`).join('')}</ul>` : ''}
      </div>
    `;
  }
  return `
    <div class="diagram-card">
      <h3>🗺️ Schéma Tactique (Par défaut : Formation [1] / [2] sur Matrice)</h3>
      <p class="muted">Demande à ton agent de te dessiner un schéma (placement, couverture de Matrice, contre-matchup) : il apparaîtra ici en direct via <code>present_coaching</code> !</p>
      <div class="diagram-wrap">${DEFAULT_TACTICAL_SVG}</div>
    </div>
  `;
}

function renderSettingsView(): string {
  const cfg = state.config || { videoDirs: [], playerLogPath: '', defaultVideoOffset_s: 72, careerBaseline: null };
  const cb = cfg.careerBaseline || { enabled: false, wins: 0, losses: 0, sinceMs: 0 };
  return `
    <div class="settings-card">
      <h3>⚙️ Paramètres (100 % portable — fonctionne pour tous les joueurs & agents)</h3>
      <div class="share-box" style="margin-top:8px;margin-bottom:10px;border:1px solid #334155">
        <b>🏆 Bilan Carrière de départ (depuis ton profil en jeu)</b><br/>
        <span class="muted">Entre ton vrai nombre de Victoires / Défaites affiché dans DoW4 : le Studio partira de ce chiffre exact et l'incrémentera tout seul avec chaque nouvelle partie !</span>
        <div style="display:flex;gap:10px;align-items:center;margin-top:8px;flex-wrap:wrap">
          <label style="display:flex;align-items:center;gap:5px;font-size:12px"><input type="checkbox" id="cfg-base-on" ${cb.enabled ? 'checked' : ''} style="width:auto"/> Activer</label>
          <label style="font-size:12px">Victoires : <input type="number" id="cfg-base-w" min="0" value="${esc(cb.wins ?? 0)}" style="width:72px"/></label>
          <label style="font-size:12px">Défaites : <input type="number" id="cfg-base-l" min="0" value="${esc(cb.losses ?? 0)}" style="width:72px"/></label>
          ${cb.enabled && cb.sinceMs ? `<span class="muted" style="font-size:11px">(référence du ${new Date(cb.sinceMs).toLocaleString('fr-FR')})</span>` : ''}
        </div>
      </div>
      <label class="field-lbl">Dossiers de vidéos (.mp4 / .mkv, un chemin par ligne)</label>
      <textarea id="cfg-vdirs" rows="5">${esc((cfg.videoDirs || []).join('\n'))}</textarea>
      <label class="field-lbl">Chemin de Player.log</label>
      <input id="cfg-plog" type="text" value="${esc(cfg.playerLogPath || '')}"/>
      <label class="field-lbl">Décalage vidéo par défaut (chargement avant 0:00 en jeu, en secondes)</label>
      <input id="cfg-offset" type="number" value="${esc(cfg.defaultVideoOffset_s ?? 72)}" style="width:120px"/>
      <div class="settings-actions">
        <button class="primary-btn" id="btn-save-cfg">💾 Sauvegarder & Rafraîchir</button>
        <button class="sec-btn" id="btn-rescan-ocr">🔍 Rescanner V/D des anciens replays (OCR local)</button>
      </div>
      <div class="share-box">
        <b>🌐 Accès Navigateur Universel (Cursor / Claude / Goose / Web) :</b><br/>
        <code>${esc(state.httpBase)}</code>
      </div>
    </div>
  `;
}

function render() {
  const root = document.getElementById('app');
  if (!root) return;

  // Preserve video element position if already mounted on replay tab
  const prevVideo = document.getElementById('studio-video') as HTMLVideoElement | null;
  const prevTime = prevVideo ? prevVideo.currentTime : state.currentVideoTime;
  const wasPlaying = prevVideo ? !prevVideo.paused : false;

  const full = state.current;
  let bodyHtml = '';
  if (state.topView === 'history') {
    bodyHtml = renderHistoryView();
  } else if (state.topView === 'settings') {
    bodyHtml = renderSettingsView();
  } else if (full) {
    const oCls = full.outcome === 'win' ? 'mc-win' : full.outcome === 'loss' ? 'mc-loss' : 'mc-neutral';
    bodyHtml = `
      <div class="match-header ${oCls}">
        <button class="sm-btn" id="btn-back-history">← Historique</button>
        <div class="mh-info">
          <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
            <b>${full.outcome === 'win' ? 'VICTOIRE' : full.outcome === 'loss' ? 'DÉFAITE' : 'REPLAY'} • ${esc(full.mapName)}</b>
            <select id="sel-replay-mode" class="sm-btn" title="Mode de jeu (1v1 / 2v2 / 3v3)" style="padding:2px 6px;font-size:12px;">
              <option value="Replay" ${!['1v1','2v2','3v3'].includes(full.matchConfig) ? 'selected' : ''}>Mode: —</option>
              <option value="1v1" ${full.matchConfig === '1v1' ? 'selected' : ''}>1v1</option>
              <option value="2v2" ${full.matchConfig === '2v2' ? 'selected' : ''}>2v2</option>
              <option value="3v3" ${full.matchConfig === '3v3' ? 'selected' : ''}>3v3</option>
            </select>
            <button class="sm-btn" id="btn-delete-replay" title="Supprimer ce replay" style="color:#f87171;border-color:rgba(248,113,113,0.35);">🗑️</button>
          </div>
          <span>${esc(full.matchConfig)} ${esc(full.gameMode)} • ${fmt(full.duration_s)} • ${esc(full.startedAt || '')}</span>
        </div>
        <div class="mh-actions">
          ${full.source === 'video-only' ? `
            <div class="wl-toggle" title="Marquer Victoire / Défaite pour le Winrate">
              <button class="wl-btn wl-w ${full.outcome === 'win' ? 'active' : ''}" data-set-wl="${esc(full.id)}" data-wl="${full.outcome === 'win' ? 'unknown' : 'win'}">V</button>
              <button class="wl-btn wl-l ${full.outcome === 'loss' ? 'active' : ''}" data-set-wl="${esc(full.id)}" data-wl="${full.outcome === 'loss' ? 'unknown' : 'loss'}">D</button>
            </div>
          ` : ''}
          ${(state.canSendMessage || state.mcpRelayOnline || state.canCreateConv) ? `<button class="primary-btn" id="btn-full-debrief">${state.canSendMessage ? '✨ Debrief Agent' : '🔗 Debrief → Agy'}</button>` : ''}
          <button class="${(state.canSendMessage || state.mcpRelayOnline || state.canCreateConv) ? 'web-btn' : 'primary-btn'}" id="btn-web-pack-full" title="1-clic pour Gemini Web / ChatGPT / Claude.ai : génère HUD + 3 clips, copie le prompt complet et ouvre le dossier">🌐 Pack Gemini / ChatGPT</button>
          <button class="sec-btn ${state.showImportBox ? 'active' : ''}" id="btn-toggle-import" title="Coller la réponse de Gemini Web / ChatGPT pour afficher chapitres, flèches et schéma">📥 Importer IA</button>
        </div>
      </div>
      ${full.kbStatus?.isOutdated ? `
        <div class="kb-outdated-banner">
          <div>
            <b>⚠️ Base de connaissances non à jour pour ce match !</b>
            <span>${esc(full.kbStatus.message)}</span>
          </div>
          <button class="warn-btn" id="btn-request-kb-update">🔄 Demander MAJ Database</button>
        </div>
      ` : ''}
      ${state.lastWebPack ? `
        <div class="webpack-banner">
          <div class="wp-top">
            <div>
              <b>🌐 Pack Web prêt !</b>
              <span>Prompt complet (${Math.round((state.lastWebPack.promptLength || 0) / 1024)} Ko) copié + ${(state.lastWebPack.files || []).length} fichier(s) prêts → <b>Ctrl+V</b> dans Gemini/ChatGPT, puis <b>Ctrl+A → glisse</b> les fichiers du dossier ouvert !</span>
            </div>
            <button class="sm-btn" id="btn-wp-close" title="Fermer">✕</button>
          </div>
          <div class="wp-actions">
            <button class="sm-btn" id="btn-wp-recopy">📋 Recopier prompt</button>
            <button class="sm-btn" id="btn-wp-open">📂 Rouvrir le dossier</button>
            <button class="sm-btn" id="btn-wp-import">📥 Coller la réponse de l'IA</button>
            ${(state.lastWebPack.files || []).map((f: any) => `<a class="wp-file" href="${esc(f.downloadUrl)}" target="_blank">${f.kind === 'video' ? '🎬' : '🖼️'} ${esc(f.name)}</a>`).join('')}
          </div>
        </div>
      ` : ''}
      ${state.showImportBox ? `
        <div class="import-box">
          <div class="imp-head">
            <b>📥 Importer le coaching depuis Gemini Web / ChatGPT / Claude.ai</b>
            <span class="muted">Colle toute la réponse de l'IA (ou juste le bloc JSON) : les chapitres, flèches vidéo et schéma tactique s'affichent direct !</span>
          </div>
          <textarea id="import-coaching-ta" rows="5" placeholder="Colle ici la réponse complète de Gemini Web ou ChatGPT...">${esc(state.importText)}</textarea>
          <div class="imp-actions">
            <button class="primary-btn" id="btn-import-submit">✨ Charger dans le Studio</button>
            <button class="sm-btn" id="btn-import-cancel">Annuler</button>
          </div>
        </div>
      ` : ''}
      <div class="subtabs">
        ${[
          ['stats', '📊 Stats & Bilan'],
          ['graphs', '📈 Graphiques & Build'],
          ['replay', '🎬 Replay & Annotations'],
          ['diagram', '🗺️ Schéma Tactique'],
        ].map(([k, l]) => `<button class="subtab ${state.matchTab === k ? 'active' : ''}" data-match-tab="${k}">${l}</button>`).join('')}
      </div>
      <div class="tab-content">
        ${state.matchTab === 'stats' ? renderMatchStatsTab(full) : ''}
        ${state.matchTab === 'graphs' ? renderMatchGraphsTab(full) : ''}
        ${state.matchTab === 'replay' ? renderMatchReplayTab(full) : ''}
        ${state.matchTab === 'diagram' ? renderMatchDiagramTab(full) : ''}
      </div>
    `;
  }

  root.innerHTML = `
    <div class="topbar">
      <div class="brand">⚡ <b>DoW4 Replay Studio</b> <span class="mode-tag">${state.mode === 'mcp' ? 'MCP App' : state.mcpRelayOnline ? '🟢 Pont Antigravity' : 'Web Live'}</span></div>
      <div class="nav">
        <button class="nav-btn ${state.topView === 'history' ? 'active' : ''}" data-top="history">📜 Historique</button>
        ${full ? `<button class="nav-btn ${state.topView === 'match' ? 'active' : ''}" data-top="match">🎮 Match actif</button>` : ''}
        <button class="nav-btn ${state.topView === 'settings' ? 'active' : ''}" data-top="settings">⚙️</button>
        <button class="nav-btn" id="btn-refresh" title="Rafraîchir">↻</button>
      </div>
    </div>
    ${state.busyMsg ? `<div class="busy-bar">⏳ ${esc(state.busyMsg)}</div>` : ''}
    ${state.ocrScan?.running ? `<div class="busy-bar">🔍 Détection auto Victoire/Défaite des anciens replays : ${state.ocrScan.done}/${state.ocrScan.total} (${state.ocrScan.foundWins}V / ${state.ocrScan.foundLosses}D trouvés)...</div>` : ''}
    <div class="main-wrap">${bodyHtml}</div>
    <div id="toast-box" class="toast" style="display:${state.toast ? 'block' : 'none'}">${esc(state.toast)}</div>
  `;

  bindEvents(prevTime, wasPlaying);
}

function bindEvents(restoreVideoTime: number, wasPlaying: boolean) {
  document.querySelectorAll('[data-top]').forEach((el) => {
    el.addEventListener('click', () => {
      state.topView = (el as HTMLElement).dataset.top as any;
      render();
    });
  });

  document.getElementById('btn-refresh')?.addEventListener('click', () => {
    refreshCatalog().then(() => showToast('Historique rafraîchi !'));
  });

  document.getElementById('btn-back-history')?.addEventListener('click', () => {
    state.topView = 'history';
    render();
  });

  document.getElementById('sel-replay-mode')?.addEventListener('change', async (e) => {
    const mode = (e.target as HTMLSelectElement).value;
    if (!state.current?.id) return;
    const id = state.current.id;
    const res = await callBackend('app_set_outcome', { replayId: id, matchConfig: mode });
    if (res?.profile) state.profile = res.profile;
    state.current.matchConfig = mode;
    const m = state.matches.find((x) => x.id === id);
    if (m) m.matchConfig = mode;
    showToast(`🎮 Mode mis à jour : ${mode}`);
    render();
  });

  document.getElementById('btn-delete-replay')?.addEventListener('click', async () => {
    if (!state.current?.id) return;
    const id = state.current.id;
    const mapName = state.current.mapName || id;
    if (!confirm(`Supprimer ce replay (${mapName}) ?`)) return;
    const base = state.httpBase || 'http://127.0.0.1:17420';
    const r = await fetch(`${base}/api/delete-replay`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ replayId: id }),
    });
    const res = await r.json();
    if (res?.profile) state.profile = res.profile;
    state.matches = state.matches.filter((x) => x.id !== id);
    state.current = null;
    state.topView = 'history';
    showToast(`🗑️ Replay supprimé (${mapName})`);
    render();
  });

  document.querySelectorAll('[data-filter]').forEach((el) => {
    el.addEventListener('click', () => {
      state.historyFilter = (el as HTMLElement).dataset.filter || 'all';
      render();
    });
  });

  document.querySelectorAll('[data-bo-filter]').forEach((el) => {
    el.addEventListener('click', () => {
      state.buildFilter = (el as HTMLElement).dataset.boFilter || 'all';
      render();
    });
  });

  document.querySelectorAll('[data-open-match]').forEach((el) => {
    el.addEventListener('click', () => {
      const id = (el as HTMLElement).dataset.openMatch!;
      const m = state.matches.find((x) => x.id === id);
      openMatch(id, m?.source === 'video-only' ? 'replay' : 'stats');
    });
  });

  document.querySelectorAll('[data-set-wl]').forEach((el) => {
    el.addEventListener('click', async (ev) => {
      ev.stopPropagation();
      const id = (el as HTMLElement).dataset.setWl!;
      const wl = (el as HTMLElement).dataset.wl as 'win' | 'loss' | 'unknown';
      const res = await callBackend('app_set_outcome', { replayId: id, outcome: wl });
      if (res?.profile) state.profile = res.profile;
      const m = state.matches.find((x) => x.id === id);
      if (m) m.outcome = wl;
      if (state.current && state.current.id === id) state.current.outcome = wl;
      showToast(wl === 'win' ? '🏆 Marqué Victoire (Winrate mis à jour !)' : wl === 'loss' ? '💀 Marqué Défaite (Winrate mis à jour !)' : '↩️ Statut réinitialisé');
      render();
    });
  });

  document.querySelectorAll('[data-match-tab]').forEach((el) => {
    el.addEventListener('click', () => {
      state.matchTab = (el as HTMLElement).dataset.matchTab as any;
      render();
    });
  });

  document.querySelectorAll('[data-jump-fight]').forEach((el) => {
    el.addEventListener('click', () => {
      const gStart = Number((el as HTMLElement).dataset.jumpFight || 0);
      const gEnd = Number((el as HTMLElement).dataset.jumpEnd || gStart + 30);
      const vStart = gStart + state.syncOffset;
      const vEnd = gEnd + state.syncOffset;
      state.askMode = 'clip';
      state.clipStart = vStart;
      state.clipEnd = vEnd;
      state.matchTab = 'replay';
      render();
      setTimeout(() => seekVideo(vStart), 120);
    });
  });

  document.querySelectorAll('[data-seek-game]').forEach((el) => {
    el.addEventListener('click', () => {
      const gT = Number((el as HTMLElement).dataset.seekGame || 0);
      state.matchTab = 'replay';
      render();
      setTimeout(() => seekVideo(gT + state.syncOffset), 120);
    });
  });

  document.querySelectorAll('[data-jump-chapter]').forEach((el) => {
    el.addEventListener('click', () => {
      const idx = Number((el as HTMLElement).dataset.jumpChapter || 0);
      const ch = state.current?.coaching?.chapters?.[idx];
      if (!ch) return;
      seekVideo(ch.time);
    });
  });

  // Video bindings
  const vid = document.getElementById('studio-video') as HTMLVideoElement | null;
  if (vid) {
    vid.playbackRate = state.playbackRate;
    if (restoreVideoTime > 0) {
      vid.addEventListener('loadedmetadata', () => {
        if (Math.abs(vid.currentTime - restoreVideoTime) > 0.5) vid.currentTime = restoreVideoTime;
        if (wasPlaying) vid.play().catch(() => {});
        updateOverlayAndReadout();
      }, { once: true });
    }
    vid.addEventListener('timeupdate', updateOverlayAndReadout);
    vid.addEventListener('seeked', updateOverlayAndReadout);
  }

  document.querySelectorAll('[data-step]').forEach((el) => {
    el.addEventListener('click', () => {
      const d = Number((el as HTMLElement).dataset.step || 0);
      const v = document.getElementById('studio-video') as HTMLVideoElement | null;
      if (v) seekVideo((v.currentTime || 0) + d);
    });
  });

  document.querySelectorAll('[data-rate]').forEach((el) => {
    el.addEventListener('click', () => {
      const r = Number((el as HTMLElement).dataset.rate || 1);
      state.playbackRate = r;
      const v = document.getElementById('studio-video') as HTMLVideoElement | null;
      if (v) v.playbackRate = r;
      document.querySelectorAll('[data-rate]').forEach((b) => b.classList.toggle('active', Number((b as HTMLElement).dataset.rate) === r));
    });
  });

  document.getElementById('toggle-ann')?.addEventListener('change', (e) => {
    state.showAnnotations = (e.target as HTMLInputElement).checked;
    updateOverlayAndReadout();
  });

  document.getElementById('sync-offset-input')?.addEventListener('change', (e) => {
    state.syncOffset = Number((e.target as HTMLInputElement).value || 0);
    updateOverlayAndReadout();
  });

  document.querySelectorAll('[data-ask-mode]').forEach((el) => {
    el.addEventListener('click', () => {
      state.askMode = (el as HTMLElement).dataset.askMode as any;
      render();
    });
  });

  document.getElementById('btn-flag-start')?.addEventListener('click', () => {
    const v = document.getElementById('studio-video') as HTMLVideoElement | null;
    state.clipStart = Math.round(v ? v.currentTime : state.currentVideoTime);
    if (state.clipEnd !== null && state.clipEnd <= state.clipStart) state.clipEnd = state.clipStart + 25;
    render();
  });

  document.getElementById('btn-flag-end')?.addEventListener('click', () => {
    const v = document.getElementById('studio-video') as HTMLVideoElement | null;
    state.clipEnd = Math.round(v ? v.currentTime : state.currentVideoTime);
    if (state.clipStart === null) state.clipStart = Math.max(0, state.clipEnd - 25);
    render();
  });

  document.getElementById('question-input')?.addEventListener('input', (e) => {
    state.questionText = (e.target as HTMLInputElement).value;
  });

  document.getElementById('btn-ask-send')?.addEventListener('click', () => sendToAgent('send'));
  document.getElementById('btn-ask-attach')?.addEventListener('click', () => sendToAgent('attach'));
  document.getElementById('btn-ask-copy')?.addEventListener('click', () => sendToAgent('copy'));
  document.getElementById('btn-ask-webpack')?.addEventListener('click', () => exportWebPack());
  document.getElementById('btn-full-debrief')?.addEventListener('click', () => {
    sendToAgent((state.canSendMessage || state.mcpRelayOnline || state.canCreateConv) ? 'send' : 'copy', 'debrief');
  });
  document.getElementById('btn-web-pack-full')?.addEventListener('click', () => exportWebPack('debrief'));
  document.getElementById('btn-toggle-import')?.addEventListener('click', () => {
    state.showImportBox = !state.showImportBox;
    render();
  });
  document.getElementById('btn-wp-close')?.addEventListener('click', () => {
    state.lastWebPack = null;
    render();
  });
  document.getElementById('btn-wp-recopy')?.addEventListener('click', async () => {
    if (state.lastWebPack?.prompt) {
      await copyTextFallback(state.lastWebPack.prompt);
      showToast('📋 Prompt complet recopié !');
    }
  });
  document.getElementById('btn-wp-open')?.addEventListener('click', async () => {
    if (state.lastWebPack?.dropDir) {
      await callBackend('app_open_folder', { dir: state.lastWebPack.dropDir });
      showToast('📂 Dossier ouvert dans l\'Explorateur !');
    }
  });
  document.getElementById('btn-wp-import')?.addEventListener('click', () => {
    state.showImportBox = true;
    render();
  });
  document.getElementById('import-coaching-ta')?.addEventListener('input', (e) => {
    state.importText = (e.target as HTMLTextAreaElement).value;
  });
  document.getElementById('btn-import-submit')?.addEventListener('click', () => importAiCoaching());
  document.getElementById('btn-import-cancel')?.addEventListener('click', () => {
    state.showImportBox = false;
    render();
  });
  document.getElementById('btn-request-kb-update')?.addEventListener('click', async () => {
    const kb = state.current?.kbStatus;
    const msg = `⚠️ La base de connaissances DoW4 Replay Studio n'est plus à jour pour mon match sur ${state.current?.mapName || 'DoW4'} (match en version ${kb?.matchVersion || 'nouvelle'}, KB actuelle en ${kb?.kbGameVersion || '?'} / ${kb?.kbPatchLabel || '?'} du ${kb?.kbUpdatedAt || '?'}). Mets à jour la database (nouveaux patch notes, changements d'équilibrage, méta pro, fichiers knowledge/*.md + knowledge/meta.json) avant d'analyser ce replay !`;
    if (state.mode === 'mcp' && mcpApp && state.canSendMessage) {
      await mcpApp.sendMessage({ role: 'user', content: [{ type: 'text', text: msg }] });
      showToast('🔄 Demande de MAJ Database envoyée à ton agent !');
    } else {
      await copyTextFallback(msg);
      showToast('📋 Demande de MAJ Database copiée dans le presse-papiers !');
    }
  });

  document.getElementById('btn-save-cfg')?.addEventListener('click', async () => {
    const vdirs = ((document.getElementById('cfg-vdirs') as HTMLTextAreaElement)?.value || '')
      .split(/\r?\n/).map((s) => s.trim()).filter(Boolean);
    const plog = (document.getElementById('cfg-plog') as HTMLInputElement)?.value?.trim() || '';
    const offset = Number((document.getElementById('cfg-offset') as HTMLInputElement)?.value || 72);
    const baseOn = Boolean((document.getElementById('cfg-base-on') as HTMLInputElement)?.checked);
    const baseW = Math.max(0, Math.round(Number((document.getElementById('cfg-base-w') as HTMLInputElement)?.value || 0)));
    const baseL = Math.max(0, Math.round(Number((document.getElementById('cfg-base-l') as HTMLInputElement)?.value || 0)));
    const prevBase = state.config?.careerBaseline;
    const changedBase = !prevBase || prevBase.wins !== baseW || prevBase.losses !== baseL || !prevBase.enabled;
    const careerBaseline = baseOn
      ? { enabled: true, wins: baseW, losses: baseL, sinceMs: changedBase ? Date.now() : (prevBase.sinceMs || Date.now()) }
      : { enabled: false, wins: baseW, losses: baseL, sinceMs: 0 };
    await callBackend('app_save_config', { videoDirs: vdirs, playerLogPath: plog, defaultVideoOffset_s: offset, careerBaseline });
    await refreshCatalog();
    showToast('✅ Paramètres & Winrate de départ sauvegardés !');
  });

  document.getElementById('btn-rescan-ocr')?.addEventListener('click', async () => {
    await fetch(`${state.httpBase}/api/scan-outcomes`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ force: true }),
    });
    showToast('🔍 Scan OCR local lancé en arrière-plan !');
  });
}

async function boot() {
  const isEmbedded = window.parent && window.parent !== window;
  if (isEmbedded) {
    try {
      const app = new App({ name: 'DoW4 Replay Studio', version: '1.0.0' }, {});
      app.ontoolresult = (result: any) => {
        if (result?.structuredContent) handleAgentCommand(result.structuredContent);
      };
      app.onhostcontextchanged = (ctx: any) => {
        if (ctx?.theme) applyDocumentTheme(ctx.theme);
        if (ctx?.styles?.variables) applyHostStyleVariables(ctx.styles.variables);
      };
      await Promise.race([
        app.connect(),
        new Promise((_, rej) => setTimeout(() => rej(new Error('timeout')), 2500)),
      ]);
      mcpApp = app;
      state.mode = 'mcp';
      const ctx = app.getHostContext();
      if (ctx?.theme) applyDocumentTheme(ctx.theme);
      if (ctx?.styles?.variables) applyHostStyleVariables(ctx.styles.variables);
      const caps: any = app.getHostCapabilities() || {};
      state.canSendMessage = Boolean(caps.message);
      state.canUpdateContext = Boolean(caps.updateModelContext);
    } catch {
      state.mode = 'browser';
    }
  }

  // Live SSE bridge:
  // - In browser/Desktop mode: receives agent push (present_coaching) + sees if Antigravity MCP pane is online to relay prompts!
  // - In Antigravity MCP mode: listens for relay_to_agent from the Desktop window and forwards via official mcpApp.sendMessage()!
  try {
    const es = new EventSource(`${state.httpBase}/api/events?role=${state.mode}`);
    es.addEventListener('ready', (ev: MessageEvent) => {
      try {
        const d = JSON.parse(ev.data);
        if (typeof d.relayOnline === 'boolean' && state.mode === 'browser') {
          state.mcpRelayOnline = d.relayOnline;
          render();
        }
      } catch {}
    });
    es.addEventListener('relay_status', (ev: MessageEvent) => {
      try {
        const d = JSON.parse(ev.data);
        if (state.mode === 'browser' && state.mcpRelayOnline !== Boolean(d.online)) {
          state.mcpRelayOnline = Boolean(d.online);
          render();
        }
      } catch {}
    });
    es.addEventListener('ocr_progress', (ev: MessageEvent) => {
      try {
        state.ocrScan = JSON.parse(ev.data);
        render();
      } catch {}
    });
    es.addEventListener('catalog_updated', () => {
      refreshCatalog().catch(() => {});
    });
    if (state.mode === 'browser') {
      es.addEventListener('studio_command', (ev: MessageEvent) => {
        try {
          handleAgentCommand(JSON.parse(ev.data));
        } catch {}
      });
    } else if (state.mode === 'mcp') {
      es.addEventListener('relay_to_agent', async (ev: MessageEvent) => {
        try {
          const d = JSON.parse(ev.data);
          if (d?.prompt && mcpApp && state.canSendMessage) {
            await mcpApp.sendMessage({ role: 'user', content: [{ type: 'text', text: d.prompt }] });
            showToast('🔗 Message relayé depuis la fenêtre Bureau → Agent !');
          }
        } catch {}
      });
    }
  } catch {}

  await refreshCatalog();
}

boot();
