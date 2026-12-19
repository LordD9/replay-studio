# How to review a match

This doc is method, not game knowledge, so it carries no evidence tags. Every game fact you use comes from the other docs, with its tag.

## Read the tags

Each claim in the other docs ends with `[L<level> <confidence> [P<patch>] | sources]`. L1 is official or game-file data. L2 is seen in several recorded competitive matches. L3 is one strong player or one match. L4 is guides or community consensus. L5 is an untested hypothesis. `P1` means the claim predates the current patch and was not rechecked.

Judge the player hardest against L1 and L2 claims. Present an L3 or L4 claim as what a named player or the community recommends, not as a rule. Present an L5 claim as an idea to try. When you rely on a `P1` claim, say that Patch 2 may have changed it. When two sources disagree, say so instead of picking one silently. When the docs say nothing about a situation, say the base has no data on it rather than filling the gap from other Dawn of War games or other RTS.

The tags are for you, not the player. Never write a tag or its codes (`L3`, `med`, `P1`) in the review. Say it in words instead: "Bikerushownz recommends it, before Patch 2", "the game files say", "an idea to try".

Compare `game_version` in this answer with the match's version. If they differ, warn the player that the notes may not match the patch the match was played on.

## Work from the telemetry

`get_match` gives what the game logged: production, losses, structures, research, upgrades, point captures, resource samples, fights with severity, and KPIs such as banking time and windows, tier timings and total income. Anchor every finding on one of these, with its match time in m:ss. The telemetry does not show positions, camera, unit control or what the player saw. Do not claim a positioning or micro error unless the video or the player's own account shows it; say what you cannot see.

Start from the fights rated critical and major, and from the moment the outcome turned. For each, look at what the player had built and banked before it, what the opponent fielded, and what was lost.

## Classify each finding

Name one class per finding, because each calls for a different fix.

A mechanical error is a right decision badly executed by hand: a missed retreat, a forgotten upgrade, an idle production building. A strategic error is a wrong plan: the wrong tech path, a composition that the opponent's army counters, an economy that cannot pay for the plan. A tactical error is a wrong local call: taking a fight on bad terms, splitting the army, chasing. A matchup knowledge error is a choice the faction docs advise against for this opponent. A reasonable decision badly executed was the right call that failed on execution; say the call was right. A correct decision that lost to chance or hidden information was right with what the player knew; say so and do not blame it.

In 2v2, also judge coordination: whether the allies fought together, whether one was left alone against two, and whether their timings and tech matched.

## Watch the turning point

The fight that turned the match deserves the most care. It is usually the critical or major fight after which the player lost units, structures or map control and never recovered. In a win, it is the fight that broke the opponent. When the match has a recording, open that fight with `get_frames`. Take one frame just before contact, two or three during the fight, and one at its end. Use the fight's `start_s` and `end_s` from `get_match`.

From the frames, write down what you see: where each army stands, what units it holds, the terrain or choke it fights in, and who engaged first. Keep that apart from what you infer. A frame shows only the player's screen, so a unit you cannot see may still be on the map.

Then answer one question: was this fight winnable? If it was, say what would have won it: a different angle, a focus target, a retreat and re-engage, an upgrade or ability that was ready, the ally's army. If it was not, say what the player should have done instead: refuse it, trade elsewhere, wait for a unit or a timing, or cut losses early.

Ground the answer in the telemetry: army value and losses from the fight, bank and production before it. Use the docs for the units involved.

Draw the answer. Add a diagram to that chapter: a top-down sketch of the fight as seen, with each army as labelled shapes, the terrain that mattered, and arrows for what should have happened. Add annotations over the video at the frame times, pointing at the units and places the note talks about.

Draw only positions the frames show. Without a recording, say the fight could not be checked on video, and judge it from the telemetry alone.

## Write the review

Lead with the two or three decisions that decided the match, not a list of everything. For each, give the time, what happened, the class, why it mattered and what to do next time, with the doc and tag it rests on. End with one habit to practise. Wins get the same review: name what worked so the player repeats it.
