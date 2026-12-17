import type { ConnectionTest } from "../api/generated/ConnectionTest";
import type { Pairing } from "../api/generated/Pairing";
import { formatWait } from "../auth/rules";
import type { Locale } from "../i18n";
import type { Messages } from "../i18n/en";

export interface Verdict {
  ok: boolean;
  text: string;
}

/** What the "Test connection" button tells the player. */
export function connectionVerdict(test: ConnectionTest, m: Messages): Verdict {
  switch (test.result) {
    case "ok":
      return { ok: true, text: m.verdict.ok };
    case "unauthorized":
      return { ok: false, text: m.verdict.unauthorized };
    case "unreachable":
      return { ok: false, text: m.verdict.unreachable(test.reason) };
    case "timeout":
      return { ok: false, text: m.verdict.timeout(test.seconds) };
    case "not_replay_studio":
      return { ok: false, text: m.verdict.notReplayStudio(test.status) };
  }
}

/** What the "Connect" button tells the player. */
export function pairingVerdict(pairing: Pairing, m: Messages, locale: Locale): Verdict {
  switch (pairing.result) {
    case "paired":
      return { ok: true, text: m.pairing.paired(pairing.device) };
    case "wrong_credentials":
      return { ok: false, text: m.pairing.wrong };
    case "too_many_attempts":
      return { ok: false, text: m.auth.tooMany(formatWait(pairing.retry_after_s, locale)) };
    case "refused":
      return { ok: false, text: m.pairing.refused(pairing.error) };
    case "unreachable":
      return { ok: false, text: m.verdict.unreachable(pairing.reason) };
    case "timeout":
      return { ok: false, text: m.verdict.timeout(pairing.seconds) };
    case "not_replay_studio":
      return { ok: false, text: m.verdict.notReplayStudio(pairing.status) };
    case "environment_override":
      return { ok: false, text: m.pairing.environment };
  }
}
