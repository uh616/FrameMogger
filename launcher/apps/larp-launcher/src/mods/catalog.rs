//! FrameMogger Curated GitHub Mod Store — 1-click live release download & safe auto-routing
//! for verified GTA VI VISE community mods directly from their official GitHub repositories.

use super::{ImportSummary, ModInventory, ModKind, ensure_mods_dirs, router};
use crate::updater::{CancelToken, HttpClient, ResponseHead, ResponseSink};
use anyhow::{Context, Result, bail, ensure};
use larp_settings::lmb_config::LmbConfig;
use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

const MAX_API_BYTES: usize = 2 << 20;
const MAX_MOD_DOWNLOAD_BYTES: usize = 700 << 20;

#[derive(Clone, Copy, Debug)]
pub struct CatalogMod {
    pub id: &'static str,
    pub name: &'static str,
    pub repo: &'static str,
    pub kind: ModKind,
    pub tagline: &'static str,
    pub size_hint: &'static str,
    pub detect: &'static [&'static str],
}

pub const CURATED_MODS: &[CatalogMod] = &[
    CatalogMod {
        id: "auto_skillcheck_616",
        name: "Auto-Skillcheck & Auto-Gym (616)",
        repo: "uh616/GTA6-Auto-Skillcheck",
        kind: ModKind::AsiPlugin,
        tagline: "Auto-completes all 18 Gym machines, Meditation, Lockpick, Hotwire & Safes",
        size_hint: "<1 MB",
        detect: &["autoskillcheck"],
    },
    CatalogMod {
        id: "anime_loading_screens_616",
        name: "Anime Loading Screens Pack (616)",
        repo: "uh616/GTA6-Anime-Loading-Screens",
        kind: ModKind::StreamAsset,
        tagline: "All 37 GTA VI loading screens in 4x anime style (native .ztd stream)",
        size_hint: "~86 MB",
        detect: &["anime_loading_screens", "anime-loading-screens", "loading_screen"],
    },
    CatalogMod {
        id: "extended_shops",
        name: "ExtendedShops",
        repo: "iMex6K/ExtendedShops",
        kind: ModKind::AsiPlugin,
        tagline: "5,000+ hairstyles/tattoos & 27,800+ clothes in Leonida shops",
        size_hint: "~21 MB",
        detect: &["extendedshops"],
    },
    CatalogMod {
        id: "leonida_outfitters",
        name: "Leonida Outfitters (WardrobeStudio)",
        repo: "SirReborn/leonida-outfitters",
        kind: ModKind::AsiPlugin,
        tagline: "24,000+ NPC outfits, hair & full Pause-Menu wardrobe",
        size_hint: "~15 MB",
        detect: &["wardrobestudio", "leonida_outfitters", "outfitters"],
    },
    CatalogMod {
        id: "leonida_map_tracker",
        name: "Leonida Map Tracker",
        repo: "dimouch-design/Leonida-Map-Tracker",
        kind: ModKind::AsiPlugin,
        tagline: "Live collectibles tracker on pause map (N menu · O toggle)",
        size_hint: "~8 MB",
        detect: &["leonidanativemap", "map-tracker", "maptracker"],
    },
    CatalogMod {
        id: "custom_radio",
        name: "GTA 6 Custom Radio",
        repo: "kunaiss/GTA-6-Custom-Radio-Station",
        kind: ModKind::AsiPlugin,
        tagline: "Custom radio wheel: local MP3/FLAC + YouTube & SoundCloud",
        size_hint: "~4 MB",
        detect: &["custom-radio", "custom_radio", "customradio"],
    },
    CatalogMod {
        id: "nofilter",
        name: "NoFilter",
        repo: "keiranross/nofilter",
        kind: ModKind::LuauScript,
        tagline: "Strips dark vignette & green/yellow atmospheric tint",
        size_hint: "<1 MB",
        detect: &["nofilter"],
    },
    CatalogMod {
        id: "vi_emotes",
        name: "VI-Emotes",
        repo: "skicarver522/VI-Emotes",
        kind: ModKind::AsiPlugin,
        tagline: "100+ dances & Fortnite-style emote wheel with NPC Party Mode",
        size_hint: "~566 MB",
        detect: &["vi-emotes", "vi_emotes"],
    },
];

impl CatalogMod {
    pub fn github_url(&self) -> String {
        format!("https://github.com/{}", self.repo)
    }

    pub fn is_installed(&self, inv: &ModInventory) -> bool {
        inv.mods.iter().any(|m| {
            let lower = m.name.to_ascii_lowercase();
            self.detect.iter().any(|tok| lower.contains(tok))
        })
    }
}

#[derive(Clone, Debug)]
pub struct CatalogInstallOutcome {
    pub mod_name: String,
    pub tag: String,
    pub summary: ImportSummary,
}

fn score_asset(name: &str) -> Option<i32> {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".exe")
        || lower.ends_with(".msi")
        || lower.ends_with(".bat")
        || lower.ends_with(".cmd")
        || lower.ends_with(".txt")
        || lower.ends_with(".sha256")
        || lower.ends_with(".minisig")
        || lower.ends_with(".pdb")
        || lower.contains("source")
        || lower.contains("sdk")
    {
        return None;
    }
    if lower.ends_with(".zip") {
        // Prefer full release archive over small hotfix archive when both exist.
        if lower.contains("hotfix") {
            Some(50)
        } else {
            Some(100)
        }
    } else if lower.ends_with(".luau") || lower.ends_with(".lua") {
        Some(90)
    } else if lower.ends_with(".asi") {
        Some(85)
    } else {
        None
    }
}

fn resolve_via_api(repo: &str, http: &dyn HttpClient) -> Result<(String, String, String)> {
    let api_url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let bytes = http
        .get_bytes(&api_url, MAX_API_BYTES)
        .with_context(|| format!("GitHub API fetch failed for {repo}"))?;
    let v: serde_json::Value = serde_json::from_slice(&bytes)?;
    let tag = v
        .get("tag_name")
        .and_then(|s| s.as_str())
        .context("Missing tag_name")?
        .trim()
        .to_string();
    let assets = v
        .get("assets")
        .and_then(|a| a.as_array())
        .context("Missing assets")?;

    let mut best: Option<(i32, String, String)> = None;
    for asset in assets {
        let name = asset.get("name").and_then(|s| s.as_str()).unwrap_or("");
        let url = asset
            .get("browser_download_url")
            .and_then(|s| s.as_str())
            .unwrap_or("");
        if name.is_empty() || url.is_empty() {
            continue;
        }
        if let Some(score) = score_asset(name)
            && best.as_ref().is_none_or(|(b, _, _)| score > *b)
        {
            best = Some((score, name.to_string(), url.to_string()));
        }
    }
    let (_, name, url) = best.with_context(|| format!("No installable release asset in {repo} {tag}"))?;
    Ok((tag, name, url))
}

fn resolve_via_html(repo: &str, http: &dyn HttpClient) -> Result<(String, String, String)> {
    let latest_url = format!("https://github.com/{repo}/releases/latest");
    let html = String::from_utf8_lossy(&http.get_bytes(&latest_url, MAX_API_BYTES)?).into_owned();
    let tag_prefix = format!("/{repo}/releases/tag/");
    let tag_start = html
        .find(&tag_prefix)
        .context("Could not find latest release tag on GitHub")?
        + tag_prefix.len();
    let tag = html[tag_start..]
        .split(['"', '\'', '?', '#', '<', ' '])
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    ensure!(!tag.is_empty(), "Empty release tag for {repo}");

    let expanded_url = format!("https://github.com/{repo}/releases/expanded_assets/{tag}");
    let exp_html =
        String::from_utf8_lossy(&http.get_bytes(&expanded_url, MAX_API_BYTES)?).into_owned();
    let dl_prefix = format!("/{repo}/releases/download/");

    let mut best: Option<(i32, String, String)> = None;
    let mut rest = exp_html.as_str();
    while let Some(pos) = rest.find(&dl_prefix) {
        let after = &rest[pos..];
        let href = after
            .split(['"', '\'', '<', ' '])
            .next()
            .unwrap_or("");
        if let Some(name) = href.rsplit('/').next()
            && let Some(score) = score_asset(name)
            && best.as_ref().is_none_or(|(b, _, _)| score > *b)
        {
            best = Some((score, name.to_string(), format!("https://github.com{href}")));
        }
        rest = &after[dl_prefix.len()..];
    }
    let (_, name, url) =
        best.with_context(|| format!("No downloadable mod asset found in {repo} {tag}"))?;
    Ok((tag, name, url))
}

struct DynamicFileSink<'a> {
    file: File,
    written: u64,
    total: u64,
    progress: Option<&'a AtomicUsize>,
}

impl ResponseSink for DynamicFileSink<'_> {
    fn head(&mut self, head: &ResponseHead) -> Result<()> {
        if let Some(len) = head.content_length {
            self.total = len;
        }
        Ok(())
    }

    fn chunk(&mut self, bytes: &[u8]) -> Result<()> {
        self.file.write_all(bytes)?;
        self.written += bytes.len() as u64;
        if let Some(prog) = self.progress {
            let pct = if self.total > 0 {
                ((self.written * 85) / self.total).min(85) as usize
            } else {
                40
            };
            prog.store(10 + pct, Ordering::Relaxed);
        }
        Ok(())
    }
}

pub fn install_catalog_mod(
    root: &Path,
    entry: &CatalogMod,
    cfg: &LmbConfig,
    http: &dyn HttpClient,
    progress: Option<&AtomicUsize>,
) -> Result<CatalogInstallOutcome> {
    if let Some(p) = progress {
        p.store(5, Ordering::Relaxed);
    }
    let (tag, asset_name, url) = resolve_via_api(entry.repo, http)
        .or_else(|_| resolve_via_html(entry.repo, http))
        .with_context(|| format!("Could not resolve latest GitHub release for {}", entry.name))?;

    let tmp_dir = ensure_mods_dirs(root)?.join(".catalog-tmp");
    fs::create_dir_all(&tmp_dir)?;
    let safe_file: String = asset_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    if safe_file.is_empty() {
        bail!("Invalid release asset filename");
    }
    let dst: PathBuf = tmp_dir.join(&safe_file);
    let _ = fs::remove_file(&dst);

    let file = File::create(&dst)?;
    let mut sink = DynamicFileSink {
        file,
        written: 0,
        total: 0,
        progress,
    };
    let cancel = CancelToken::default();
    let dl_res = http.stream(&url, MAX_MOD_DOWNLOAD_BYTES, &[], &mut sink, &cancel);
    drop(sink);
    if let Err(err) = dl_res {
        let _ = fs::remove_file(&dst);
        return Err(err).with_context(|| format!("Failed downloading {asset_name} from GitHub"));
    }

    if let Some(p) = progress {
        p.store(96, Ordering::Relaxed);
    }
    let import_res = router::import_paths(root, std::slice::from_ref(&dst), cfg);
    let _ = fs::remove_file(&dst);
    let summary = import_res?;
    if let Some(p) = progress {
        p.store(100, Ordering::Relaxed);
    }
    Ok(CatalogInstallOutcome {
        mod_name: entry.name.to_string(),
        tag,
        summary,
    })
}
