# Restart menu — 2026-11-28

- Prime/foot menu: **Restart** above Quit (`win.restart`).
- Flow (Alice’s memory is correct): the app **fully exits**, then comes back.
  The “mini launcher” is a detached `sh` child that waits until the old PID
  is gone (`kill -0` poll, ~5s cap), then `exec`s `~/bin/asx-browser` when
  present (else `current_exe`). No separate `.dmg` / helper binary on Linux.
- Why not spawn the binary first: default GApplication is single-instance;
  a child started while the parent still holds the D-Bus name would hand off
  to the dying parent. Wait-then-exec avoids that race.
- Session is saved via `shutdown` before quit; relaunch uses no CLI args
  (session restore). Env from the dying process is inherited by `sh`/`exec`.
- Installed `~/.local/bin/asx-satellite`.
