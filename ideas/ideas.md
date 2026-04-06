# Here are the features most likely to hook users and make g spread, ranked by impact-to-effort:

## Tier 1 — Instant Hooks (high virality, reasonable effort)
- g whoops — Instantly fix the last commit message. Typos in commit messages are universally relatable. g whoops "fixed typo" → amends the message, done. One-liner fix for something everyone googles. [done]
- g push with preview — Already in the concept doc. Showing a summary of what you're about to push (commit count, file list, destination) before it happens. The guardrail that people wish existed. [done]
- g sync — Pull + rebase/merge with guided conflict resolution. Conflicts are the #1 reason people fear Git. An interactive "pick yours / theirs / open editor" flow would be a massive differentiator.
- g stash / g stash pop with names — g stash "WIP auth stuff" instead of the cryptic default stash messages. Named stashes that you can list and pick from interactively.
## Tier 2 — Sticky Features (keep users coming back)
- g clean — Already in the concept. Safely prune merged/stale branches with a preview. People accumulate dozens of dead branches and never clean up.
- g diff — A human-readable diff summary: "You changed 3 files: added 42 lines, removed 12 lines. Biggest change: src/login.rs". Not a replacement for git diff, but a quick "what did I actually touch?" overview.
 g blame "why" — Instead of raw git blame, answer "who last changed this file and why?" with commit messages inline. Could even summarize: "This file was mostly written by you (80%), last changed 3 days ago."
## Tier 3 — Viral / Shareable Moments
- g stats — Personal dev stats: commits this week, most-edited files, streaks. Gamification. People love sharing these screenshots.
- g map --open — Auto-render the .dot to SVG and open in browser. Zero friction from command to visual.