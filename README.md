# FrameMogger v0.9.1-fm1 — 616 Edition

Curated stability, FPS & modding fork of **Larp More Better v0.9.1 (Moonshot)** for Windows x64 — featuring **19 verified `Cache: NONE` upstream fixes** (zero shader recompilation), **Moonshot root mod discovery**, a built-in **1-Click GitHub Mod Store**, and an **Obsidian & Liquid Chrome** desktop launcher UI.

![FrameMogger Launcher Preview](assets/framemogger-preview.png)

[Download Drop-In Patch (v0.9.1-fm1)](https://github.com/uh616/FrameMogger/releases/latest) · [Interactive Leonida Map & PC Guide (`6i6.lol/gta6`)](https://6i6.lol/gta6) · [Upstream `larp-more-better`](https://github.com/larp-more-better/larp-more-better)

> **No proprietary title files or copyrighted game assets are included.** You must supply your own legally owned Xbox Series (GDK) title directory. Licensed under **GPL-3.0-or-later** with full corresponding source code and upstream credits.

---

## What's Inside (v0.9.1-fm1)

### 19 Curated `Cache: NONE` Engine Fixes (Zero Shader Rebuild)
Built with the official `--profile dist` Fat-LTO (`x86-64-v3`) profile on top of `v0.9.1` (`8e9044a`):

**FPS, Frame Pacing & VRAM:**
- **PR `#1142`** (`woobinn` / `binu3b3`) — Adds explosion/fire compute shader `[compute e99d19aac5b0bcb4]` to `AUDITED_ALIAS_PIPELINES`, fixing the permanent half-FPS drop after the first explosion/fire.
- **PR `#998`** (`Vemast`) — Two-ended coalescing allocator for `pc material records` + `LARP_PC_RECORD_MIB` forwarding (eliminates millions of `pc_records_refused`).
- **PR `#1334`** (`sikrohytv125`) — Fixes the 2-second freeze the first time a wet surface is shown with Ray Reconstruction.
- **PR `#1339`** (`sikrohytv125`) — Expands descriptor view tables and waits for slots instead of dropping draws.
- **PR `#1348`** (`MoncefAfif`) — Avoids duplicate descriptor watch collection per changed range.
- **PR `#1345`** (`MoncefAfif`) — Bounds empty texture heaps and reduces VRAM allocation overhead on 8–12 GB GPUs.
- **PR `#1124`** (`Rafaelh9siX`) — Frame Warp with Streamline Frame Generation (up to 4x on RTX 40).

**GPU Stability & Crash Fixes:**
- **PR `#1371`** (`BUZZARDGTA`) — Retires detached placed-buffer heaps behind GPU fence (`#1159` / `0x887A0005` prevention).
- **PR `#1346`** (`MoncefAfif`) — Removes stale shared-counter entries on UAV release.
- **PR `#1250`** (`kalashnikxvxiii`) — Pins `cmpxchg16b` registers in `async_order_ring` so `ptr` is never `rbx`.
- **PR `#1412`, `#1413`, `#1414`** (`BUZZARDGTA`) — Idle memory refresh, post-rewind fence wait safety, and ExecuteIndirect active graphics query preservation.

**Visuals, Mods & Controller QOL:**
- **PR `#1335`** (`sikrohytv125`) — Uses proper BT.601 color tables for Bink in-game videos/cutscenes.
- **PR `#1048`** (`Zaxoosh`) — Fixes Vignette (Dark Edges) CB4 override on Moonshot PC bindless pipelines.
- **PR `#1051`** (`Zaxoosh`) — Discovers VISE `xinput1_4.dll` and `bin/mods` in Moonshot native layout.
- **PR `#1369` + `#1368`** (`BUZZARDGTA`) — Releases DualSense adaptive triggers on the pause map + raises controller poll thread priority to `ABOVE_NORMAL`.
- **PR `#831`** (`MaximiliumM`) — Photo Mode shutter saves PNG photos.

---

### FrameMogger Desktop Launcher Upgrades
- **Moonshot Root Mod Discovery Fix:** Automatically detects VISE (`xinput1_4.dll`), `plugins\*.asi`, `scripts\*.luau`, and `mods\stream\` directly in the Moonshot `v0.9.1` root folder (while keeping full backwards compatibility with legacy `bin\` installs).
- **Built-In 1-Click GitHub Mod Store (`Store (8)`):** Downloads the latest release directly from official GitHub repositories and routes `.asi` / `.luau` / `.ztd` safely with Zip-Slip & x64 PE checks:
  - [`uh616/GTA6-Auto-Skillcheck`](https://github.com/uh616/GTA6-Auto-Skillcheck) — Auto-Skillcheck & Auto-Gym (all 18 machines, meditation, lockpick, hotwire, safes)
  - [`uh616/GTA6-Anime-Loading-Screens`](https://github.com/uh616/GTA6-Anime-Loading-Screens) — All 37 loading screens in 4x anime style (`.ztd`)
  - [`iMex6K/ExtendedShops`](https://github.com/iMex6K/ExtendedShops) — 5,000+ hairstyles/tattoos & 27,800+ clothes
  - [`SirReborn/leonida-outfitters`](https://github.com/SirReborn/leonida-outfitters) — WardrobeStudio / 24,000+ NPC outfits
  - [`dimouch-design/Leonida-Map-Tracker`](https://github.com/dimouch-design/Leonida-Map-Tracker) — Live pause-map collectible tracker
  - [`kunaiss/GTA-6-Custom-Radio-Station`](https://github.com/kunaiss/GTA-6-Custom-Radio-Station) — Custom radio wheel (MP3/FLAC/YouTube/SoundCloud)
  - [`keiranross/nofilter`](https://github.com/keiranross/nofilter) — Strips vignette & green/yellow screen tint
  - [`skicarver522/VI-Emotes`](https://github.com/skicarver522/VI-Emotes) — 100+ dances & emote wheel
- **Obsidian & Liquid Chrome UI:** Custom dark theme, procedural moonlit skyline, live **`Mods (N)`** counter in header, GPU & mod telemetry on Home, preset tier badges (`SUB-5 → LTN → HTN → CHADLITE → TRUE ADAM`), ready-to-use `CHAD - 12GB Stream (OBS)` preset, and 1-click **Leonida Map (`6i6.lol/gta6`)** button.

---

## 1-Click Drop-In Install (Over Existing LarpMoreBetter v0.9.1)

1. Close GTA VI (`larp.exe`) and `larp-launcher.exe`.
2. Download `FrameMogger-0.9.1-fm1-dropin.zip` from [Releases](https://github.com/uh616/FrameMogger/releases/latest) and extract into your existing `LarpMoreBetter-0.9.1` folder.
3. Run **`INSTALL_FRAMEMOGGER.bat`**:
   - Automatically backs up all original `v0.9.1` files to `backup_original_091\`
   - Installs the patched `larp_runtime.dll` (19 fixes), FrameMogger `larp-launcher.exe`, and presets
   - Syncs SHA-256 hashes in `larp-manifest.json`, `larp-manifest.sha256`, `moonshot-setup.json`, and `release-manifest.json` — **zero Native Setup and zero shader recompilation required!**
4. Want to revert to stock `v0.9.1` anytime? Run **`RESTORE_ORIGINAL_091.bat`**.

---

## Upstream Credits & License

- Built on **[larp-more-better](https://github.com/larp-more-better/larp-more-better)** (`v0.9.1` / `8e9044a`) and **[larp-frontier](https://git.gtahub.st/cuddlyblanket/larp-frontier)** by **CuddlyBlanket**.
- Full credit to every upstream PR author listed above (`woobinn`/`binu3b3`, `Vemast`, `sikrohytv125`, `MoncefAfif`, `Rafaelh9siX`, `BUZZARDGTA`, `kalashnikxvxiii`, `Zaxoosh`, `MaximiliumM`) and all `larp-more-better` contributors (see [CREDITS.md](CREDITS.md) and [LICENSE](LICENSE)).
- Licensed under **GPL-3.0-or-later**.
