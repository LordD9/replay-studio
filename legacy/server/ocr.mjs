import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { findFfmpegBins } from './media.mjs';

const execFileAsync = promisify(execFile);

function normalizeOcrText(raw) {
  return String(raw || '')
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toUpperCase()
    .replace(/0/g, 'O')
    .replace(/[1|!]/g, 'I')
    .replace(/5/g, 'S')
    .replace(/4/g, 'A')
    .replace(/3/g, 'E')
    .replace(/[^A-Z\s]/g, ' ')
    .replace(/\s+/g, ' ')
    .trim();
}

export function classifyOutcomeText(rawText) {
  const norm = normalizeOcrText(rawText);
  if (!norm) return null;
  if (/V[IL]CTO[IL]RE|V[IL]CTORY/.test(norm)) return 'win';
  if (/D[EF][EF][AE]?[IL]TE|DEFEAT/.test(norm)) return 'loss';
  return null;
}

const WIN_OCR_PS = `
param([string]$ListPath)
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
$Paths = Get-Content -Raw -Encoding UTF8 $ListPath | ConvertFrom-Json
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation\`1' })[0]
function Await($WinRtTask, $ResultType) {
  $asTask = $asTaskGeneric.MakeGenericMethod($ResultType)
  $netTask = $asTask.Invoke($null, @($WinRtTask))
  $netTask.Wait(-1) | Out-Null
  $netTask.Result
}
$null = [Windows.Storage.StorageFile, Windows.Storage, ContentType=WindowsRuntime]
$null = [Windows.Graphics.Imaging.BitmapDecoder, Windows.Graphics.Imaging, ContentType=WindowsRuntime]
$null = [Windows.Media.Ocr.OcrEngine, Windows.Foundation, ContentType=WindowsRuntime]
$ocr = [Windows.Media.Ocr.OcrEngine]::TryCreateFromUserProfileLanguages()
$out = @{}
foreach ($p in $Paths) {
  if (-not (Test-Path $p)) { continue }
  try {
    $sf = Await ([Windows.Storage.StorageFile]::GetFileFromPathAsync($p)) ([Windows.Storage.StorageFile])
    $stream = Await ($sf.OpenAsync([Windows.Storage.FileAccessMode]::Read)) ([Windows.Storage.Streams.IRandomAccessStream])
    $dec = Await ([Windows.Graphics.Imaging.BitmapDecoder]::CreateAsync($stream)) ([Windows.Graphics.Imaging.BitmapDecoder])
    $bmp = Await ($dec.GetSoftwareBitmapAsync()) ([Windows.Graphics.Imaging.SoftwareBitmap])
    $res = Await ($ocr.RecognizeAsync($bmp)) ([Windows.Media.Ocr.OcrResult])
    $stream.Dispose()
    $out[$p] = ($res.Text -replace '\\s+', ' ').Trim()
  } catch {
    $out[$p] = ''
  }
}
$out | ConvertTo-Json -Compress
`;

async function ocrBatchImages(imagePaths, tmpDir) {
  if (!imagePaths.length) return {};
  if (process.platform === 'win32') {
    const psPath = path.join(tmpDir, 'win_ocr_batch.ps1');
    const listPath = path.join(tmpDir, 'images.json');
    fs.writeFileSync(psPath, WIN_OCR_PS, 'utf8');
    fs.writeFileSync(listPath, JSON.stringify(imagePaths), 'utf8');
    try {
      const { stdout } = await execFileAsync(
        'powershell.exe',
        ['-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', psPath, '-ListPath', listPath],
        { timeout: 30_000, windowsHide: true, maxBuffer: 4 * 1024 * 1024 }
      );
      const parsed = JSON.parse(String(stdout || '{}').trim() || '{}');
      return parsed && typeof parsed === 'object' ? parsed : {};
    } catch {
      return {};
    }
  }

  // Linux / macOS fallback via tesseract if installed
  const map = {};
  for (const img of imagePaths) {
    try {
      const { stdout } = await execFileAsync('tesseract', [img, 'stdout', '--psm', '6'], { timeout: 10_000 });
      map[img] = String(stdout || '').replace(/\s+/g, ' ').trim();
    } catch {
      map[img] = '';
    }
  }
  return map;
}

/**
 * Extracts 4 tiny centered end-screen crops (-8s, -16s, -28s, -45s from end) via fast ffmpeg -sseof
 * and runs local 0-token OCR to detect VICTOIRE/VICTORY vs DEFAITE/DEFEAT.
 */
export async function detectOutcomeFromVideo(videoPath) {
  if (!videoPath || !fs.existsSync(videoPath)) {
    return { outcome: 'unknown', rawText: '', error: 'missing_video' };
  }
  const { ffmpeg } = await findFfmpegBins();
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'dow4-ocr-'));
  try {
    const offsets = [-8, -16, -28, -45];
    const imgs = [];
    for (const off of offsets) {
      const out = path.join(tmpDir, `end_${Math.abs(off)}.png`);
      try {
        await execFileAsync(
          ffmpeg,
          [
            '-hide_banner',
            '-loglevel',
            'error',
            '-y',
            '-sseof',
            String(off),
            '-i',
            videoPath,
            '-frames:v',
            '1',
            '-vf',
            'crop=iw*0.40:ih*0.58:iw*0.30:ih*0.12',
            out,
          ],
          { timeout: 15_000, windowsHide: true }
        );
        if (fs.existsSync(out)) imgs.push({ off, path: out });
      } catch {
        // skip offset if video shorter than offset
      }
    }

    if (!imgs.length) return { outcome: 'unknown', rawText: '' };
    const texts = await ocrBatchImages(imgs.map((x) => x.path), tmpDir);
    for (const item of imgs) {
      const raw = texts[item.path] || '';
      const cls = classifyOutcomeText(raw);
      if (cls) {
        return { outcome: cls, rawText: raw, offset_s: item.off };
      }
    }
    return { outcome: 'unknown', rawText: Object.values(texts).filter(Boolean).join(' | ').slice(0, 120) };
  } finally {
    try {
      fs.rmSync(tmpDir, { recursive: true, force: true });
    } catch {}
  }
}
