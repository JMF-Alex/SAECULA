# CLAUDE.md

@AGENTS.md

## Claude-specific notes

- The project rules, commands and layout are in `AGENTS.md` (imported above); follow them.
- On Windows the Bash tool is Git Bash: quoted heredocs that contain apostrophes can fail to
  parse, so write files with the Write tool instead of `cat <<EOF`.
- PowerShell 5.1 `Set-Content -Encoding utf8` adds a BOM; avoid it for source files.
- To check the app visually, build the dev feature, launch `target/debug/saecula.exe`, and
  capture only the game window (`GetWindowRect` on the process's `MainWindowHandle`), never
  the whole screen. Synthetic keys must be posted to the window (`PostMessage` with a
  scancode) because winit reads physical scancodes and focus stealing is blocked.
- Files stay under 250 lines (300 hard max) and folders stay small: split by feature into
  subfolders instead of growing a file (rule 4 in `AGENTS.md`). Check with
  `find apps crates tests -name "*.rs" | xargs wc -l | sort -n | tail`.
- Before finishing: fmt, clippy for both feature sets, and the full test suite must pass.
