import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';

const execFileAsync = promisify(execFile);

let cachedBins = null;

function walkFindExe(dir, exeName, maxDepth = 4) {
  if (!dir || maxDepth < 0 || !fs.existsSync(dir)) return null;
  let entries;
  try {
    entries = fs.readdirSync(dir, { withFileTypes: true });
  } catch {
    return null;
  }
  for (const e of entries) {
    const full = path.join(dir, e.name);
    if (e.isFile() && e.name.toLowerCase() === exeName.toLowerCase()) return full;
    if (e.isDirectory() && maxDepth > 0) {
      const found = walkFindExe(full, exeName, maxDepth - 1);
      if (found) return found;
    }
  }
  return null;
}

export async function findFfmpegBins() {
  if (cachedBins) return cachedBins;
  const isWin = process.platform === 'win32';
  const ffName = isWin ? 'ffmpeg.exe' : 'ffmpeg';
  const fpName = isWin ? 'ffprobe.exe' : 'ffprobe';

  const tryBin = async (bin) => {
    try {
      await execFileAsync(bin, ['-version'], { timeout: 4000 });
      return bin;
    } catch {
      return null;
    }
  };

  let ffmpeg = await tryBin(ffName);
  let ffprobe = await tryBin(fpName);

  if (isWin && (!ffmpeg || !ffprobe)) {
    const localApp = process.env.LOCALAPPDATA || path.join(os.homedir(), 'AppData', 'Local');
    const wingetPkg = path.join(localApp, 'Microsoft', 'WinGet', 'Packages');
    const wingetLinks = path.join(localApp, 'Microsoft', 'WinGet', 'Links');
    if (!ffmpeg) {
      const cand = path.join(wingetLinks, ffName);
      ffmpeg = fs.existsSync(cand) ? cand : walkFindExe(wingetPkg, ffName, 4);
    }
    if (!ffprobe) {
      const cand = path.join(wingetLinks, fpName);
      ffprobe = fs.existsSync(cand) ? cand : walkFindExe(wingetPkg, fpName, 4);
    }
  }

  cachedBins = { ffmpeg, ffprobe };
  return cachedBins;
}

export async function probeVideo(videoPath) {
  const { ffprobe } = await findFfmpegBins();
  if (!ffprobe) throw new Error('ffprobe introuvable (installe ffmpeg)');
  const { stdout } = await execFileAsync(
    ffprobe,
    [
      '-v', 'error',
      '-select_streams', 'v:0',
      '-show_entries', 'stream=width,height,r_frame_rate,codec_name',
      '-show_entries', 'format=duration,size',
      '-of', 'json',
      videoPath,
    ],
    { timeout: 15000 }
  );
  const json = JSON.parse(stdout);
  const stream = json.streams?.[0] || {};
  const format = json.format || {};
  return {
    width: Number(stream.width || 1920),
    height: Number(stream.height || 802),
    codec: stream.codec_name || 'h264',
    duration_s: Number(format.duration || 0),
    size_bytes: Number(format.size || 0),
  };
}

/**
 * Extract ONE full-resolution frame + ONE zoomed native HUD strip at `atSeconds`.
 */
export async function extractFrame(videoPath, atSeconds, outDir) {
  const { ffmpeg } = await findFfmpegBins();
  if (!ffmpeg) throw new Error('ffmpeg introuvable');
  fs.mkdirSync(outDir, { recursive: true });
  const t = Math.max(0, Number(atSeconds || 0));
  const tag = `t${String(Math.floor(t / 60)).padStart(2, '0')}m${String(Math.floor(t % 60)).padStart(2, '0')}s`;
  const framePath = path.join(outDir, `frame_${tag}.jpg`);
  const hudPath = path.join(outDir, `hud_${tag}.jpg`);

  const info = await probeVideo(videoPath).catch(() => ({ width: 1920, height: 802 }));
  const W = info.width;
  const H = info.height;

  // Full native resolution frame
  await execFileAsync(
    ffmpeg,
    ['-y', '-v', 'error', '-ss', t.toFixed(2), '-i', videoPath, '-frames:v', '1', '-q:v', '2', framePath],
    { timeout: 25000 }
  );

  // Crisp native HUD composite: Top-Left resources/alerts + Bottom unit bar (exact pixels, zero downscale blur!)
  const ecoW = Math.round(W * 0.22);
  const ecoH = Math.round(H * 0.14);
  const barX = Math.round(W * 0.16);
  const barW = Math.round(W * 0.68);
  const barY = Math.round(H * 0.89);
  const barH = H - barY;
  const filter = `[0:v]split=2[a][b];[a]crop=${ecoW}:${ecoH}:0:0,pad=${barW}:${ecoH}:0:0:black[top];[b]crop=${barW}:${barH}:${barX}:${barY}[bot];[top][bot]vstack=inputs=2`;

  await execFileAsync(
    ffmpeg,
    ['-y', '-v', 'error', '-ss', t.toFixed(2), '-i', videoPath, '-frames:v', '1', '-filter_complex', filter, '-q:v', '2', hudPath],
    { timeout: 25000 }
  ).catch(() => {});

  return { framePath, hudPath: fs.existsSync(hudPath) ? hudPath : null, width: W, height: H, at_s: t };
}

/**
 * Extract a lightweight, crisp 720p/12fps MP4 clip for a fight window [startSeconds .. endSeconds].
 */
export async function extractClip(videoPath, startSeconds, endSeconds, outDir, label = 'clip') {
  const { ffmpeg } = await findFfmpegBins();
  if (!ffmpeg) throw new Error('ffmpeg introuvable');
  fs.mkdirSync(outDir, { recursive: true });
  const start = Math.max(0, Number(startSeconds || 0));
  const dur = Math.min(120, Math.max(5, Number(endSeconds || start + 25) - start));
  const safeLabel = String(label || 'clip').replace(/[^a-zA-Z0-9_-]/g, '_');
  const tag = `${safeLabel}_${Math.floor(start)}s_${Math.floor(start + dur)}s`;
  const clipPath = path.join(outDir, `${tag}.mp4`);

  await execFileAsync(
    ffmpeg,
    [
      '-y', '-v', 'error',
      '-ss', start.toFixed(2),
      '-t', dur.toFixed(2),
      '-i', videoPath,
      '-vf', 'scale=1280:-2,fps=12',
      '-c:v', 'libx264',
      '-preset', 'veryfast',
      '-crf', '27',
      '-an',
      '-movflags', '+faststart',
      clipPath,
    ],
    { timeout: 60000 }
  );

  const stat = fs.statSync(clipPath);
  return {
    clipPath,
    start_s: start,
    end_s: start + dur,
    duration_s: dur,
    size_mb: Math.round((stat.size / (1024 * 1024)) * 100) / 100,
  };
}

/**
 * Generate native-resolution HUD contact sheets (0 blur!):
 * - sheet_eco_army.jpg : Top-Left resources + Bottom unit bar every `ecoEvery`s (default 20s)
 * - sheet_minimap.jpg  : Bottom-Left minimap grid every `mapEvery`s (default 40s)
 * - end_frames         : Full-res captures of last 16s, 8s, 3s
 */
export async function generateHudSheets(videoPath, outDir, opts = {}) {
  const { ffmpeg } = await findFfmpegBins();
  if (!ffmpeg) throw new Error('ffmpeg introuvable');
  fs.mkdirSync(outDir, { recursive: true });

  const info = await probeVideo(videoPath);
  const W = info.width;
  const H = info.height;
  const dur = info.duration_s;
  const ecoEvery = opts.ecoEvery || (dur > 1500 ? 30 : 20);
  const mapEvery = opts.mapEvery || (dur > 1500 ? 45 : 30);

  const ecoRows = Math.min(36, Math.max(1, Math.floor(dur / ecoEvery)));
  const mapTiles = Math.min(25, Math.max(1, Math.floor(dur / mapEvery)));
  const mapCols = 5;
  const mapRows = Math.ceil(mapTiles / mapCols);

  const sheetEcoPath = path.join(outDir, 'sheet_eco_army.jpg');
  const sheetMinimapPath = path.join(outDir, 'sheet_minimap.jpg');

  // Native pixel crop geometry (even dimensions for yuv420p compatibility!)
  const even = (n) => Math.max(2, Math.floor(n / 2) * 2);
  const ecoW = even(W * 0.13);
  const ecoH = even(H * 0.055);
  const barX = even(W * 0.165);
  const barW = even(W * 0.56);
  const barY = even(H * 0.905);
  const barH = even(H - barY);

  const mapW = even(W * 0.145);
  const mapH = even(H * 0.29);
  const mapY = even(H - mapH);

  // Fast seek extraction (-ss before -i) -> ~4 seconds even on 3 GB 60fps videos!
  const tmpEcoDir = path.join(outDir, '_tmp_eco');
  const tmpMapDir = path.join(outDir, '_tmp_map');
  fs.mkdirSync(tmpEcoDir, { recursive: true });
  fs.mkdirSync(tmpMapDir, { recursive: true });

  const runBatch = async (items, worker, concurrency = 4) => {
    let idx = 0;
    const runners = Array.from({ length: concurrency }, async () => {
      while (idx < items.length) {
        const cur = items[idx++];
        await worker(cur).catch(() => {});
      }
    });
    await Promise.all(runners);
  };

  // 1) Grab native eco + unit bar strips every `ecoEvery`s
  const ecoTimes = [];
  for (let i = 0; i < ecoRows; i++) ecoTimes.push({ idx: i, t: i * ecoEvery });
  const stripFilter = `[0:v]split=2[e][u];[e]crop=${ecoW}:${ecoH}:0:0,scale=-2:${barH}[ec];[u]crop=${barW}:${barH}:${barX}:${barY}[un];[ec][un]hstack=inputs=2`;

  await runBatch(ecoTimes, async ({ idx, t }) => {
    const out = path.join(tmpEcoDir, `f_${String(idx).padStart(3, '0')}.jpg`);
    await execFileAsync(
      ffmpeg,
      ['-y', '-v', 'error', '-ss', String(t), '-i', videoPath, '-frames:v', '1', '-filter_complex', stripFilter, '-q:v', '3', out],
      { timeout: 15000 }
    );
  });

  const ecoFiles = fs.readdirSync(tmpEcoDir).filter((f) => f.endsWith('.jpg')).sort();
  if (ecoFiles.length > 0) {
    await execFileAsync(
      ffmpeg,
      ['-y', '-v', 'error', '-i', path.join(tmpEcoDir, 'f_%03d.jpg'), '-vf', `tile=1x${ecoFiles.length}:padding=2:color=0x111827`, '-frames:v', '1', '-q:v', '3', sheetEcoPath],
      { timeout: 25000 }
    ).catch(() => {});
  }

  // 2) Grab native minimap tiles every `mapEvery`s
  const mapTimes = [];
  for (let i = 0; i < mapTiles; i++) mapTimes.push({ idx: i, t: i * mapEvery });
  await runBatch(mapTimes, async ({ idx, t }) => {
    const out = path.join(tmpMapDir, `m_${String(idx).padStart(3, '0')}.jpg`);
    await execFileAsync(
      ffmpeg,
      ['-y', '-v', 'error', '-ss', String(t), '-i', videoPath, '-frames:v', '1', '-vf', `crop=${mapW}:${mapH}:0:${mapY}`, '-q:v', '3', out],
      { timeout: 15000 }
    );
  });

  const mapFiles = fs.readdirSync(tmpMapDir).filter((f) => f.endsWith('.jpg')).sort();
  if (mapFiles.length > 0) {
    const rows = Math.ceil(mapFiles.length / mapCols);
    await execFileAsync(
      ffmpeg,
      ['-y', '-v', 'error', '-i', path.join(tmpMapDir, 'm_%03d.jpg'), '-vf', `tile=${mapCols}x${rows}:padding=3:color=0x0f172a`, '-frames:v', '1', '-q:v', '3', sheetMinimapPath],
      { timeout: 25000 }
    ).catch(() => {});
  }

  fs.rmSync(tmpEcoDir, { recursive: true, force: true });
  fs.rmSync(tmpMapDir, { recursive: true, force: true });

  // 3) End screens (Stats / Graphs) at full native quality
  const endFrames = [];
  for (const back of [14, 7, 2.5]) {
    const ss = Math.max(0, dur - back);
    const p = path.join(outDir, `end_m${String(Math.round(back)).padStart(2, '0')}.jpg`);
    await execFileAsync(
      ffmpeg,
      ['-y', '-v', 'error', '-ss', ss.toFixed(2), '-i', videoPath, '-frames:v', '1', '-q:v', '2', p],
      { timeout: 20000 }
    ).catch(() => {});
    if (fs.existsSync(p)) endFrames.push(p);
  }

  return {
    videoInfo: info,
    sheetEcoPath: fs.existsSync(sheetEcoPath) ? sheetEcoPath : null,
    sheetMinimapPath: fs.existsSync(sheetMinimapPath) ? sheetMinimapPath : null,
    endFrames,
    ecoEvery,
    mapEvery,
  };
}
