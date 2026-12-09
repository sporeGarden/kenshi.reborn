//! All-games desk drink — Kenshi proof #1 reads the mantle telemetry.
//!
//! Paths (chair):
//!   Desktop\KenshiReborn\telemetry\game-desk.json
//!   Desktop\KenshiReborn\telemetry\game-profiles\
//!   Desktop\KenshiReborn\telemetry\evolutions\

use serde_json::Value;
use std::fs;
use std::path::PathBuf;

fn desk_root() -> PathBuf {
    // engine/kenshi-reborn → ../../telemetry
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("telemetry")
}

fn read_json(path: &PathBuf) -> Option<Value> {
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

/// Print living desk: absorbed titles + evolution briefs + next actions.
pub fn run() {
    let root = desk_root();
    let desk_path = root.join("game-desk.json");
    let evo_dir = root.join("evolutions");
    let profiles_dir = root.join("game-profiles");

    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║  KENSHI REBORN — ALL-GAMES DESK                        ║");
    println!("║  Mantle: ludoSpring science → this child → every title ║");
    println!("╚══════════════════════════════════════════════════════════╝\n");
    println!("  telemetry: {}\n", root.display());

    let Some(desk) = read_json(&desk_path) else {
        println!("  ⚠ no game-desk.json yet");
        println!("  Run: python engine/sourDough/absorb_all_games.py");
        return;
    };

    println!("◆ MANTLE");
    println!(
        "  law: {}",
        desk.get("law").and_then(|v| v.as_str()).unwrap_or("?")
    );
    println!(
        "  parent: {}",
        desk.get("parent").and_then(|v| v.as_str()).unwrap_or("?")
    );
    println!(
        "  child:  {}",
        desk.get("child").and_then(|v| v.as_str()).unwrap_or("?")
    );
    println!(
        "  titles: {}",
        desk.get("title_count").and_then(|v| v.as_u64()).unwrap_or(0)
    );
    if let Some(ts) = desk.get("evolved_at").and_then(|v| v.as_str()) {
        println!("  evolved_at: {ts}");
    }
    println!();

    println!("◆ ABSORBED TITLES");
    if let Some(titles) = desk.get("titles").and_then(|v| v.as_array()) {
        for t in titles {
            let name = t.get("title").and_then(|v| v.as_str()).unwrap_or("?");
            let samples = t.get("samples").and_then(|v| v.as_u64()).unwrap_or(0);
            let avg_w = t.get("avg_w").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let peak_c = t.get("peak_c").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let util = t.get("avg_util").and_then(|v| v.as_f64()).unwrap_or(0.0);
            println!(
                "  • {name:20} samples={samples:<5} avg_w={avg_w:>7.1} peak_c={peak_c:>5.1} util={util:>5.1}%"
            );
        }
    } else {
        println!("  (none)");
    }
    println!();

    println!("◆ EVOLUTIONS (tissue mastication)");
    let mut evo_count = 0u32;
    if evo_dir.is_dir() {
        let mut entries: Vec<_> = fs::read_dir(&evo_dir)
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.path()
                    .extension()
                    .map(|x| x == "md")
                    .unwrap_or(false)
            })
            .collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            evo_count += 1;
            let path = e.path();
            let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("?");
            let preview = fs::read_to_string(&path)
                .ok()
                .map(|s| {
                    s.lines()
                        .filter(|l| l.starts_with("## "))
                        .take(4)
                        .map(|l| l.trim_start_matches("## ").to_string())
                        .collect::<Vec<_>>()
                        .join(" · ")
                })
                .unwrap_or_default();
            println!("  • {name}");
            if !preview.is_empty() {
                println!("      sections: {preview}");
            }
        }
    }
    if evo_count == 0 {
        println!("  (none — run telemetry/evolve-now.ps1)");
    }
    println!();

    println!("◆ PROFILE FILES");
    if profiles_dir.is_dir() {
        for e in fs::read_dir(&profiles_dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.extension().map(|x| x == "json").unwrap_or(false) {
                println!("  • {}", p.file_name().and_then(|s| s.to_str()).unwrap_or("?"));
            }
        }
    }
    println!();

    println!("◆ NEXT (engine)");
    println!("  1. cargo run --release -- --desk     (this)");
    println!("  2. cargo run --release -- --orc      (Phase 4 scene→DrawList)");
    println!("  3. cargo run --release -- --flow     (mesh cost PID)");
    println!("  4. cargo run --release -- --mesh <path>");
    println!("  5. python engine/sourDough/absorb_engine_targets.py");
    println!("  6. absorb + evolve after Ogre / MeitouClient play");
    println!();
    println!("  Desk drink OK.");
}
