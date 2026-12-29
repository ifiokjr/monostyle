---
monostyle: patch
---

# Keep `monostyle fix` from replacing file symlinks

When you pass a file symlink explicitly, `monostyle fix` now reports the path and exits before editing any files, including in `--dry-run` mode. Pass the target path directly to fix it.
