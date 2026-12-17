import type { ConnectionTest } from "../api/generated/ConnectionTest";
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
