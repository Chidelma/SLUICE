# CLAUDE.md - Sluice

This repository follows `~/.claude/CLAUDE.md`. This file adds what is special
to Sluice.

- Read `README.md`, `CONTEXT.md` and `docs/architecture.md` first.
- The plan and its slices are in `docs/web-plan.md`. Mark a slice done there
  when it merges.
- Gates: `./scripts/gates.sh`. Run them through the Mac lock:
  `TACHYON_LOCK_ROOT=~/Library/Caches/mac-locks/sluice MAC_HEAVY_SLOTS=1 mac-heavy --owner sluice-<name> -- ./scripts/gates.sh`.
- `~/.local/share/sluice-ci/linux-dev.zsh <worktree> <log> '<command>'` runs one
  command in the Linux image for quick checks.
- The web page (`web/`, KWYCKR and DuVay): `./scripts/gates-web.sh` on the Mac.
  The plan for the web app is `docs/web-plan.md`.
- The Linux lane (`~/.local/share/sluice-ci/linux-lane.zsh`) and the Windows
  lane (`~/.local/share/sluice-ci/windows-lane.zsh`) run the Rust gates there.
- Shared clone `~/Developer/AnvilTargets/git/SLUICE`, worktrees
  `~/Developer/AnvilTargets/work/SLUICE/<name>`, build folders
  `/Volumes/ANVIL/Builds/targets/sluice-<name>`, logs `/Volumes/ANVIL/Logs/SLUICE/`.
- Commits use the GitHub no-reply address
  `31836193+Chidelma@users.noreply.github.com` (set in the shared clone). Never
  merge pull requests through GitHub: it writes the account's real address into
  the merge commit.
