# CI-CAPTURE-LETTERBOX-1 r1 — Hands Phase 2 capture evidence (PR #1489, Merge 96)

## Pins
- Head: `3bf0730c60e9df87a984afd569284ce5e77dcc49` (`origin/ci-capture-letterbox-1`)
- Base / single parent: `57197ed9a1fdf054570121f3e065a7b454eb14bd` (`origin/main`)
- Tree: `1375c206e160b485b0fc812d4748bf36c5272f8a`
- Patch-id (stable): `67e72b8dce2d94f404b05a3b68878f16dc5a33d1`
- Diff: 1 file, +17/−0, `scripts/capture-packaged-frames.sh`, mode 100755 → 100755
- `git diff --check` clean, 0 trailers, `bash -n scripts/capture-packaged-frames.sh` clean, 0 Rust / workflow / asset changes

## Binary
`/workspace/fd1-target/debug/powrush-client`, mtime 2026-12-22 10:39:35 ET (after main `57197ed9` at 10:18 ET), sha256 `a3b8415e5f2a29201c07cf089974a46842fa050eefa99863b52f4f82738c07aa`. `strings`: `powrush.sim.v1` 1, `NetPredictPersistPlugin` 60. No cargo build was run, because #1489 changes no Rust.

## Runs
Each case ran `scripts/capture-packaged-frames.sh` from `/tmp/hands-ccl1-r1` on Hands Xvfb `:291` with lavapipe. Each case used its own dist dir (`dist-<case>/`: symlinks to the binary and to the clone's `assets/`) and its own output dir. The Xvfb left by the script was stopped before the next case, so each case got a screen of its own size.
- A: `POWRUSH_DISPLAY=:291 POWRUSH_CAPTURE_W=1920 POWRUSH_CAPTURE_H=1080 POWRUSH_CAPTURE_N=2` (CI default size, 2 frames), exit 0
- B: `POWRUSH_DISPLAY=:291 POWRUSH_CAPTURE_W=1280 POWRUSH_CAPTURE_H=800 POWRUSH_CAPTURE_N=2`, exit 0
- C: `POWRUSH_DISPLAY=:291 POWRUSH_CAPTURE_W=3840 POWRUSH_CAPTURE_H=1240 POWRUSH_CAPTURE_N=1 POWRUSH_CAPTURE_DEADLINE=80 POWRUSH_CAPTURE_NO_UI=1` (offline-build hero env, display changed from :198 to :291), exit 0

### A — 1920x1080
```
pre frame 1920x1080 colours=21884; sending XTEST Return
frame 1 South/North edge colours=1/1: letterboxed homeland flyover intro; sending XTEST space to Skip Intro
frame 1 after Skip Intro South/North edge colours=1073/188
frame 1 1920x1080 East edge colours=1026
frame 1 1920x1080 South edge colours=1073
frame 1 1920x1080 West edge colours=875
frame 1 1920x1080 North edge colours=188
frame 2 1920x1080 East edge colours=1026
frame 2 1920x1080 South edge colours=1073
frame 2 1920x1080 West edge colours=875
frame 2 1920x1080 North edge colours=186
pre/post AE=2073600
powrush::capture no-UI line count=0 (want 0)
PASS: 2 1920x1080 frames after Return (pre/post AE=2073600) in /tmp/hands-ccl1-r1-evidence/1920x1080
```

### B — 1280x800
```
pre frame 1280x800 colours=5411; sending XTEST Return
frame 1 South/North edge colours=1/1: letterboxed homeland flyover intro; sending XTEST space to Skip Intro
frame 1 after Skip Intro South/North edge colours=934/168
frame 1 1280x800 East edge colours=792
frame 1 1280x800 South edge colours=934
frame 1 1280x800 West edge colours=833
frame 1 1280x800 North edge colours=168
frame 2 1280x800 East edge colours=814
frame 2 1280x800 South edge colours=944
frame 2 1280x800 West edge colours=836
frame 2 1280x800 North edge colours=166
pre/post AE=1021650
powrush::capture no-UI line count=0 (want 0)
PASS: 2 1280x800 frames after Return (pre/post AE=1021650) in /tmp/hands-ccl1-r1-evidence/1280x800
```
An earlier 1280x800 attempt failed with `FAIL: not 1280x800` because the Xvfb left by case A on :291 was still 1920x1080, so the root grab was 1920x1080. That was a harness setup issue, not the script. It is kept in `1280x800-attempt1-stale-xvfb/` and was rerun on a fresh :291.

### C — 3840x1240 library hero (UI camera off)
```
lived UI camera off (POWRUSH_CAPTURE_NO_UI)
pre frame 3840x1240 colours=56031; sending XTEST Return
frame 1 3840x1240 East edge colours=501
frame 1 3840x1240 South edge colours=1345
frame 1 3840x1240 West edge colours=449
frame 1 3840x1240 North edge colours=494
pre/post AE=4747560
powrush::capture no-UI line count=1 (want 1)
PASS: 1 3840x1240 frames after Return (pre/post AE=4747560) in /tmp/hands-ccl1-r1-evidence/hero-3840x1240
```
No "sending XTEST space" line: Space was not pressed.

## Logs, sockets
- Script logs and client logs (`.client.log`) for A, B and C: 0 panics, 0 ERROR.
- Socket monitor sampled every 2 s while each client ran (A 25, B 17, C 24 samples). The client held 2 socket fds, and none of them appeared in its `/proc/<pid>/net/tcp|tcp6|udp|udp6`. `ss -lntup` showed no powrush listener.

## Files
| File | Size | sha256 |
|---|---|---|
| `1920x1080/frame-01.png` | 1920x1080 | `cea55066f2ec68370e6651bfae6c1f28e648ae1a493486c8db8b19759e80353c` |
| `1920x1080/frame-02.png` | 1920x1080 | `4da3a6d6f8e9281fd2b42f645cf024685ef160cd16652d0236cb4c89e1a2a06d` |
| `1280x800/frame-01.png` | 1280x800 | `ee7c15886ad3c1f934779028d5da34987e998aa077842161ccb727dc738b7a36` |
| `1280x800/frame-02.png` (not on sheet, not pushed) | 1280x800 | `2fdb75e61ee92859cc4ec9492398f5e755afe052a77f669efd7f16ee788d6580` |
| `hero-3840x1240/frame-01.png` | 3840x1240 | `be1c17da220a9ff2f44d24cf8f87fab2b283b75b59ddf33d462144b9819d52d1` |
| `sheet-2x2.png` | 1920x1190 | `9cd6d0bd12bdad1ee69a8fdcb18a34063ef875707b3f9b823c25774c19323ee3` |
