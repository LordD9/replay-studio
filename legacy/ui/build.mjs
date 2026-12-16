import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import esbuild from '../server/node_modules/esbuild/lib/main.js';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const outDir = path.join(__dirname, 'dist');
fs.mkdirSync(outDir, { recursive: true });

const built = await esbuild.build({
  entryPoints: [path.join(__dirname, 'src', 'app.ts')],
  bundle: true,
  format: 'iife',
  target: 'es2022',
  minify: true,
  write: false,
  nodePaths: [path.join(__dirname, '..', 'server', 'node_modules')],
});

const js = built.outputFiles[0].text;

const css = `
:root {
  --bg: var(--color-background-primary, #0b1120);
  --bg2: var(--color-background-secondary, #111827);
  --bg3: var(--color-background-tertiary, #1e293b);
  --fg: var(--color-text-primary, #f1f5f9);
  --muted: var(--color-text-secondary, #94a3b8);
  --border: var(--color-border-primary, #1f2937);
  --accent: #10b981;
  --win: #10b981;
  --loss: #ef4444;
  --warn: #f59e0b;
  --info: #38bdf8;
}
* { box-sizing: border-box; margin: 0; padding: 0; }
body {
  background: var(--bg);
  color: var(--fg);
  font-family: var(--font-sans, 'Segoe UI', system-ui, -apple-system, sans-serif);
  font-size: 13px;
  line-height: 1.4;
  overflow-x: hidden;
}
.topbar {
  position: sticky; top: 0; z-index: 30;
  display: flex; justify-content: space-between; align-items: center; gap: 8px;
  padding: 8px 12px;
  background: var(--bg2);
  border-bottom: 1px solid var(--border);
}
.brand { display: flex; align-items: center; gap: 6px; font-size: 14px; }
.mode-tag { font-size: 10px; font-weight: 700; padding: 1px 6px; border-radius: 99px; background: rgba(16,185,129,0.18); color: #6ee7b7; border: 1px solid rgba(16,185,129,0.4); }
.nav { display: flex; gap: 5px; }
.nav-btn, .pill-btn, .sm-btn, .sec-btn, .primary-btn {
  border: 1px solid var(--border); border-radius: 6px; cursor: pointer;
  background: var(--bg3); color: var(--fg); font-size: 12px; padding: 5px 9px;
  transition: background 0.12s, border-color 0.12s;
}
.nav-btn.active, .pill-btn.active, .sm-btn.active { background: #065f46; border-color: #10b981; color: #ecfdf5; font-weight: 700; }
.primary-btn { background: #059669; border-color: #10b981; color: #fff; font-weight: 700; }
.primary-btn:hover { background: #10b981; }
.sm-btn { padding: 3px 7px; font-size: 11px; }
.main-wrap { padding: 10px 12px 24px; max-width: 1080px; margin: 0 auto; }
.busy-bar { background: #1e3a8a; color: #dbeafe; padding: 6px 12px; font-size: 12px; font-weight: 600; text-align: center; }

/* Profile Bar (LoL style) */
.profile-bar {
  display: flex; flex-wrap: wrap; align-items: center; gap: 12px;
  background: linear-gradient(135deg, rgba(6,78,59,0.35), rgba(15,23,42,0.85));
  border: 1px solid rgba(16,185,129,0.35); border-radius: 10px; padding: 10px 14px; margin-bottom: 8px;
}
.wr-box { min-width: 110px; }
.wr-val { font-size: 24px; font-weight: 900; color: #34d399; line-height: 1.1; }
.wr-sub { font-size: 11px; color: var(--muted); font-weight: 600; }
.kpi-strip { display: flex; flex-wrap: wrap; gap: 8px; flex: 1; }
.mini-kpi { background: rgba(15,23,42,0.7); border: 1px solid var(--border); border-radius: 8px; padding: 5px 10px; display: flex; flex-direction: column; min-width: 72px; }
.mini-kpi span { font-size: 10px; color: var(--muted); text-transform: uppercase; }
.mini-kpi b { font-size: 14px; color: var(--fg); }
.mini-kpi small { font-size: 10px; color: var(--muted); }
.fac-row { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 8px; }
.fac-chip { font-size: 11px; background: var(--bg2); border: 1px solid var(--border); border-radius: 99px; padding: 2px 9px; display: inline-flex; align-items: center; gap: 5px; }
.fac-chip i, .fac-dot { width: 8px; height: 8px; border-radius: 50%; display: inline-block; }

.filter-bar { display: flex; flex-wrap: wrap; gap: 5px; margin-bottom: 10px; }
.match-list { display: flex; flex-direction: column; gap: 7px; }
.match-card {
  display: grid; grid-template-columns: 112px 1fr auto; gap: 10px; align-items: center;
  padding: 9px 12px; border-radius: 8px; cursor: pointer;
  border: 1px solid var(--border); border-left-width: 5px; background: var(--bg2);
  transition: transform 0.1s, border-color 0.15s;
}
.match-card:hover { transform: translateX(2px); border-color: #34d399; }
.mc-win { border-left-color: var(--win); background: linear-gradient(90deg, rgba(16,185,129,0.12), var(--bg2) 40%); }
.mc-loss { border-left-color: var(--loss); background: linear-gradient(90deg, rgba(239,68,68,0.12), var(--bg2) 40%); }
.mc-neutral { border-left-color: #64748b; }
.mc-outcome { font-weight: 900; font-size: 12px; letter-spacing: 0.4px; }
.mc-win .mc-outcome { color: #34d399; }
.mc-loss .mc-outcome { color: #f87171; }
.mc-mode { font-size: 11px; color: var(--fg); font-weight: 600; }
.mc-date { font-size: 10px; color: var(--muted); }
.mc-map { font-weight: 800; font-size: 13.5px; }
.mc-gmode { font-size: 11px; font-weight: 600; color: var(--muted); margin-left: 5px; }
.mc-rosters { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; margin: 3px 0; font-size: 11.5px; }
.tag-fac { border: 1px solid var(--border); border-radius: 4px; padding: 1px 6px; background: rgba(15,23,42,0.5); font-weight: 700; }
.mc-vs { color: var(--muted); font-weight: 600; }
.mc-sub { font-size: 11px; color: var(--muted); }
.mc-right { display: flex; flex-direction: column; align-items: flex-end; gap: 4px; }
.badge { font-size: 10px; font-weight: 700; padding: 2px 7px; border-radius: 99px; white-space: nowrap; }
.badge-fight { background: rgba(239,68,68,0.18); color: #fca5a5; border: 1px solid rgba(239,68,68,0.4); }
.badge-vid { background: rgba(56,189,248,0.16); color: #7dd3fc; border: 1px solid rgba(56,189,248,0.35); }
.badge-coach { background: rgba(16,185,129,0.2); color: #6ee7b7; border: 1px solid rgba(16,185,129,0.45); }
.badge-dim { background: var(--bg3); color: var(--muted); }

/* Match Detail */
.match-header {
  display: flex; align-items: center; justify-content: space-between; gap: 10px; flex-wrap: wrap;
  padding: 8px 12px; border-radius: 8px; border: 1px solid var(--border); border-left-width: 5px; margin-bottom: 8px;
}
.mh-info { flex: 1; display: flex; flex-direction: column; }
.mh-info b { font-size: 14px; }
.mh-info span { font-size: 11px; color: var(--muted); }
.subtabs { display: flex; gap: 4px; border-bottom: 1px solid var(--border); margin-bottom: 10px; overflow-x: auto; }
.subtab { background: transparent; border: none; border-bottom: 2px solid transparent; color: var(--muted); padding: 7px 11px; font-size: 12px; font-weight: 700; cursor: pointer; white-space: nowrap; }
.subtab.active { color: #34d399; border-bottom-color: #10b981; }

.coach-summary { background: rgba(16,185,129,0.14); border: 1px solid rgba(16,185,129,0.45); border-radius: 8px; padding: 9px 12px; margin-bottom: 10px; font-size: 12.5px; }
.teams-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin-bottom: 10px; }
.team-box { background: var(--bg2); border: 1px solid var(--border); border-radius: 8px; padding: 8px 10px; }
.team-title { font-size: 11px; text-transform: uppercase; color: var(--muted); font-weight: 800; margin-bottom: 5px; }
.player-row { display: flex; align-items: center; gap: 6px; padding: 3px 5px; border-radius: 5px; font-size: 12px; }
.player-row.is-local { background: rgba(16,185,129,0.14); }
.you-tag { margin-left: auto; background: #059669; color: #fff; font-size: 9px; font-weight: 800; padding: 1px 5px; border-radius: 4px; }
.ai-tag { margin-left: auto; background: #475569; color: #e2e8f0; font-size: 9px; font-weight: 800; padding: 1px 5px; border-radius: 4px; }
.stats-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(145px, 1fr)); gap: 7px; margin-bottom: 12px; }
.stat-card { background: var(--bg2); border: 1px solid var(--border); border-radius: 7px; padding: 7px 10px; display: flex; flex-direction: column; }
.stat-card span { font-size: 10.5px; color: var(--muted); }
.stat-card b { font-size: 15px; margin-top: 2px; }
.section-title { font-size: 11.5px; font-weight: 800; text-transform: uppercase; letter-spacing: 0.4px; color: #6ee7b7; margin: 12px 0 6px; }
.flags-list { display: flex; flex-direction: column; gap: 5px; }
.flag-row { display: flex; flex-direction: column; gap: 1px; padding: 7px 10px; border-radius: 6px; border-left: 4px solid; background: var(--bg2); font-size: 12px; }
.flag-row span { font-size: 11px; color: var(--muted); }
.flag-good { border-left-color: var(--win); }
.flag-warn { border-left-color: var(--warn); }
.flag-critical { border-left-color: var(--loss); }

/* Charts & Build Order */
.chart-card { background: var(--bg2); border: 1px solid var(--border); border-radius: 8px; padding: 9px 10px; margin-bottom: 10px; }
.chart-head { display: flex; justify-content: space-between; align-items: center; gap: 8px; margin-bottom: 6px; font-size: 12px; flex-wrap: wrap; }
.chart-svg { width: 100%; height: auto; display: block; }
.fights-list { display: flex; flex-direction: column; gap: 6px; margin-bottom: 10px; }
.fight-pill {
  display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 6px;
  text-align: left; padding: 7px 10px; border-radius: 7px; cursor: pointer;
  background: var(--bg2); color: var(--fg); border: 1px solid var(--border); border-left-width: 4px;
}
.fight-pill.sev-critical { border-left-color: var(--loss); }
.fight-pill.sev-major { border-left-color: var(--warn); }
.fight-pill.sev-skirmish { border-left-color: var(--info); }
.bo-list { max-height: 260px; overflow-y: auto; border: 1px solid var(--border); border-radius: 7px; background: var(--bg2); }
.bo-row { display: flex; align-items: center; gap: 8px; padding: 4px 9px; border-bottom: 1px solid rgba(255,255,255,0.04); cursor: pointer; font-size: 12px; }
.bo-row:hover { background: var(--bg3); }
.bo-t { font-family: monospace; color: var(--muted); min-width: 44px; }
.bo-kind { font-size: 10px; font-weight: 700; text-transform: uppercase; padding: 1px 5px; border-radius: 4px; min-width: 62px; text-align: center; }
.kind-unit { background: rgba(16,185,129,0.2); color: #6ee7b7; }
.kind-building { background: rgba(56,189,248,0.2); color: #7dd3fc; }
.kind-upgrade { background: rgba(167,139,250,0.22); color: #ddd6fe; }
.kind-research { background: rgba(245,158,11,0.2); color: #fcd34d; }
.kind-capture { background: rgba(148,163,184,0.2); color: #cbd5e1; }

/* Replay Stage & Annotations */
.video-stage { position: relative; width: 100%; background: #000; border-radius: 8px; overflow: hidden; border: 1px solid var(--border); }
.video-stage video { width: 100%; display: block; max-height: 430px; background: #000; }
#annotation-svg { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; z-index: 10; }
.chapter-banner {
  position: absolute; top: 8px; left: 8px; right: 8px; z-index: 12; pointer-events: none;
  background: rgba(9, 13, 24, 0.88); border: 1px solid rgba(16,185,129,0.55); border-radius: 7px;
  padding: 6px 10px; font-size: 12px; color: #f8fafc; align-items: center; gap: 8px;
}
.video-controls {
  display: flex; flex-wrap: wrap; align-items: center; gap: 7px; justify-content: space-between;
  padding: 7px 9px; background: var(--bg2); border: 1px solid var(--border); border-radius: 7px; margin-top: 6px;
}
.time-readout { font-family: monospace; font-size: 12px; font-weight: 700; color: #6ee7b7; }
.btn-group { display: flex; gap: 3px; }
.toggle-lbl, .sync-lbl { font-size: 11px; color: var(--muted); display: inline-flex; align-items: center; gap: 4px; }
.sync-lbl input { background: var(--bg3); border: 1px solid var(--border); color: var(--fg); border-radius: 4px; padding: 2px 4px; font-size: 11px; }
.markers-strip { display: flex; flex-wrap: wrap; gap: 5px; margin-top: 7px; }
.marker-chip { border: 1px solid var(--border); border-radius: 99px; padding: 3px 8px; font-size: 11px; cursor: pointer; background: var(--bg2); color: var(--fg); }
.marker-chip.m-fight { border-color: rgba(239,68,68,0.5); color: #fca5a5; }
.marker-chip.m-chap { border-color: rgba(16,185,129,0.5); color: #6ee7b7; }

.ask-panel { background: var(--bg2); border: 1px solid rgba(16,185,129,0.4); border-radius: 8px; padding: 9px 10px; margin-top: 9px; }
.ask-top { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 6px; margin-bottom: 7px; }
.clip-flags { display: flex; align-items: center; gap: 5px; }
.flag-btn { border-color: #f59e0b; color: #fde68a; }
.ask-row { display: flex; gap: 6px; }
.ask-row input { flex: 1; background: var(--bg); border: 1px solid var(--border); border-radius: 6px; padding: 6px 9px; color: var(--fg); font-size: 12px; }
.prepared-bar { margin-top: 6px; font-size: 11.5px; color: #6ee7b7; }
.prepared-bar a { color: #38bdf8; }

.chapters-list { display: flex; flex-direction: column; gap: 6px; }
.chapter-item { background: var(--bg2); border: 1px solid var(--border); border-radius: 7px; padding: 7px 10px; cursor: pointer; }
.chapter-item.active { border-color: #10b981; background: rgba(16,185,129,0.12); }
.ch-head { display: flex; align-items: center; gap: 7px; font-size: 12.5px; }
.ch-time { font-family: monospace; font-size: 11px; color: #6ee7b7; font-weight: 700; }
.ch-note { font-size: 12px; color: var(--muted); margin-top: 3px; }
.sev-dot { width: 9px; height: 9px; border-radius: 50%; flex-shrink: 0; display: inline-block; }
.sev-good { background: var(--win); }
.sev-warn { background: var(--warn); }
.sev-critical { background: var(--loss); }
.sev-info { background: var(--info); }

.diagram-card, .settings-card { background: var(--bg2); border: 1px solid var(--border); border-radius: 8px; padding: 12px; }
.diagram-card h3, .settings-card h3 { font-size: 14px; margin-bottom: 4px; }
.diagram-wrap { margin-top: 10px; overflow-x: auto; }
.diagram-legend { margin-top: 10px; padding-left: 18px; font-size: 12px; color: var(--muted); }
.field-lbl { display: block; font-size: 11px; font-weight: 700; color: var(--muted); margin: 10px 0 4px; }
.settings-card textarea, .settings-card input { width: 100%; background: var(--bg); border: 1px solid var(--border); color: var(--fg); border-radius: 6px; padding: 6px 8px; font-family: monospace; font-size: 12px; }
.settings-actions { margin-top: 10px; }
.share-box { margin-top: 12px; padding: 8px 10px; border-radius: 6px; background: var(--bg3); font-size: 12px; }
.muted { color: var(--muted); }
.empty-msg { padding: 20px; text-align: center; color: var(--muted); background: var(--bg2); border: 1px dashed var(--border); border-radius: 8px; }
.toast { position: fixed; bottom: 14px; right: 14px; z-index: 50; background: #065f46; color: #ecfdf5; border: 1px solid #34d399; border-radius: 8px; padding: 8px 13px; font-size: 12px; font-weight: 700; box-shadow: 0 8px 24px rgba(0,0,0,0.45); }
.mh-actions { display: flex; gap: 6px; align-items: center; flex-wrap: wrap; }
.web-btn { background: linear-gradient(135deg, #2563eb, #7c3aed); color: #fff; border: 1px solid rgba(147,197,253,0.4); border-radius: 6px; padding: 6px 10px; font-size: 12px; font-weight: 700; cursor: pointer; white-space: nowrap; }
.web-btn:hover { filter: brightness(1.12); }
.sec-btn.active { border-color: #38bdf8; color: #38bdf8; }
.webpack-banner { margin-top: 8px; background: rgba(37,99,235,0.14); border: 1px solid rgba(96,165,250,0.45); border-radius: 8px; padding: 9px 11px; font-size: 12px; }
.wp-top { display: flex; justify-content: space-between; align-items: flex-start; gap: 8px; }
.wp-top span { color: #cbd5e1; margin-left: 6px; }
.wp-actions { display: flex; gap: 6px; flex-wrap: wrap; align-items: center; margin-top: 7px; }
.wp-file { background: var(--bg2); border: 1px solid var(--border); color: #93c5fd; text-decoration: none; font-size: 11px; padding: 3px 7px; border-radius: 5px; }
.wp-file:hover { border-color: #60a5fa; }
.import-box { margin-top: 8px; background: var(--bg2); border: 1px solid #38bdf8; border-radius: 8px; padding: 10px 12px; }
.imp-head { display: flex; flex-direction: column; gap: 2px; margin-bottom: 7px; font-size: 12px; }
.import-box textarea { width: 100%; background: var(--bg); border: 1px solid var(--border); color: var(--fg); border-radius: 6px; padding: 7px 9px; font-family: monospace; font-size: 11.5px; resize: vertical; }
.imp-actions { display: flex; gap: 8px; margin-top: 7px; }
.kb-outdated-banner { margin-top: 8px; background: rgba(245,158,11,0.16); border: 1px solid #f59e0b; border-radius: 8px; padding: 9px 12px; display: flex; justify-content: space-between; align-items: center; gap: 10px; font-size: 12px; }
.kb-outdated-banner b { color: #fcd34d; display: block; margin-bottom: 2px; }
.kb-outdated-banner span { color: #fde68a; }
.warn-btn { background: #d97706; color: #fff; border: none; border-radius: 6px; padding: 6px 10px; font-size: 12px; font-weight: 700; cursor: pointer; white-space: nowrap; }
.warn-btn:hover { background: #b45309; }
.wl-toggle { display: inline-flex; gap: 3px; }
.wl-btn { width: 24px; height: 22px; border-radius: 5px; border: 1px solid var(--border); background: var(--bg3); color: var(--muted); font-size: 11px; font-weight: 800; cursor: pointer; }
.wl-btn:hover { border-color: #94a3b8; color: var(--fg); }
.wl-btn.wl-w.active { background: #059669; border-color: #34d399; color: #fff; }
.wl-btn.wl-l.active { background: #dc2626; border-color: #f87171; color: #fff; }
@media (max-width: 600px) {
  .match-card { grid-template-columns: 1fr; }
  .teams-grid { grid-template-columns: 1fr; }
  .mc-right { flex-direction: row; align-items: center; }
}
`;

const html = `<!DOCTYPE html>
<html lang="fr">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>DoW4 Replay Studio</title>
  <style>${css}</style>
</head>
<body>
  <div id="app"></div>
  <script>window.__STUDIO_HTTP_BASE__ = "__STUDIO_HTTP_BASE_PLACEHOLDER__";</script>
  <script>${js}</script>
</body>
</html>`;

const outPath = path.join(outDir, 'studio.html');
fs.writeFileSync(outPath, html, 'utf8');
console.log(`[ok] Built ${outPath} (${(Buffer.byteLength(html, 'utf8') / 1024).toFixed(1)} KB)`);
