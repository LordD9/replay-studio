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

## Write the review

Lead with the two or three decisions that decided the match, not a list of everything. For each, give the time, what happened, the class, why it mattered and what to do next time, with the doc and tag it rests on. End with one habit to practise. Wins get the same review: name what worked so the player repeats it.
