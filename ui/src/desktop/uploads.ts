import type { UploadJob } from "../api/generated/UploadJob";
import type { Uploads } from "../api/generated/Uploads";
import { formatBytesOf, formatEta } from "../format";
import type { Locale } from "../i18n";
import type { Messages } from "../i18n/en";

/**
 * The line the tray shows, `Envoi 2/2 — 12,2 / 13,3 Go — 4 min`: the second of two, counting the
 * uploads done since the app started. `null` when nothing waits.
 */
export function uploadsLine(uploads: Uploads, m: Messages, locale: Locale): string | null {
  const queued = uploads.jobs.filter((job) => job.state.state !== "done");
  const done = uploads.jobs.length - queued.length;
  const at = queued.findIndex((job) => job.state.state === "uploading");
  const job: UploadJob | undefined = queued[at];
  if (job?.state.state === "uploading") {
    const bytes = formatBytesOf(job.sent ?? 0, job.size, locale);
    const eta = job.state.eta_s === null ? null : formatEta(job.state.eta_s);
    return m.uploads.line.uploading(done + at + 1, uploads.jobs.length, bytes, eta);
  }
  if (queued.length === 0) {
    return null;
  }
  return uploads.paused
    ? m.uploads.line.paused(queued.length)
    : m.uploads.line.waiting(queued.length);
}

/** The file name, from a Windows or a POSIX path. */
export function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}
