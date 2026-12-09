//! Bit 5 — Hub hill / sky locale weld → DrawList → Phase 5 GPU → live window.
//!
//! Priority locale from Kevin play 2026-12-09 (hill by Hub · staring@sky).

use crate::material::{MaterialLib, ResolvedMaterial};
use crate::mesh3d;
use crate::orc::{self, SceneManager, Transform};
use crate::orc_managers::ManagerSeat;
use crate::render3d;
use serde_json::json;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const KENSHI: &str = r"M:\SteamLibrary\steamapps\common\Kenshi\data";

fn hub_sky_mesh_paths() -> Vec<PathBuf> {
    [
        // Core Hub / route
        r"newland\Assets\Things\Stem_Hub.mesh",
        r"newland\Assets\Things\PlankrouteHUB.mesh",
        // Camp on the hill
        r"buildings\furniture\new_furniture01\Camp_tent2.mesh",
        r"buildings\furniture\new_furniture01\Camp_tent1.mesh",
        // Rocks / outcrop under the stars
        r"newland\Assets\Rocks\Cliffnail_03.mesh",
        r"newland\Assets\Rocks\AngledOutcrop01.mesh",
        r"newland\Assets\Rocks\AirRock01.mesh",
        r"newland\Assets\Rocks\Canyon_BLock_Smaller06_FLINT.mesh",
        // Flavor
        r"buildings\misc\signboard2 trade.mesh",
        r"buildings\StormBuildings\Outhouse_WoodParts.mesh",
        r"animal\meshes\bull.mesh",
        r"animal\meshes\goat.mesh",
    ]
    .iter()
    .map(|rel| PathBuf::from(KENSHI).join(rel))
    .collect()
}

fn telemetry_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("telemetry")
}

fn build_hub_scene() -> (SceneManager, Vec<serde_json::Value>, Vec<String>) {
    let mut scene = SceneManager::new();
    let mut loaded: Vec<serde_json::Value> = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    let golden = std::f32::consts::PI * (3.0 - 5.0_f32.sqrt());

    for (i, path) in hub_sky_mesh_paths().into_iter().enumerate() {
        let label = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("mesh");
        if !path.is_file() {
            missing.push(path.display().to_string());
            println!("  · missing {}", path.display());
            continue;
        }
        match mesh3d::load_mesh(path.to_str().unwrap_or("")) {
            Some(mesh) => {
                let verts = mesh.positions.len();
                let inds = mesh.indices.len();
                let mid = scene.register_mesh(mesh);
                // Spiral on the hill — eye-relative friendly cluster
                let angle = i as f32 * golden;
                let radius = 2.5 + (i as f32) * 0.85;
                let node = scene.create_child(
                    0,
                    label,
                    Transform::translate(radius * angle.cos(), 0.0, radius * angle.sin()),
                );
                scene.attach_mesh(node, mid);
                println!("  ✓ {label}  verts={verts} inds={inds}");
                loaded.push(json!({
                    "name": label,
                    "path": path.display().to_string(),
                    "verts": verts,
                    "inds": inds,
                    "mesh_id": mid,
                    "node": node,
                }));
            }
            None => {
                missing.push(path.display().to_string());
                println!("  × failed parse {}", path.display());
            }
        }
    }
    (scene, loaded, missing)
}

fn resolve_materials(scene: &SceneManager) -> (HashMap<String, ResolvedMaterial>, Vec<ResolvedMaterial>) {
    let lib = MaterialLib::kenshi_defaults();
    let mut mat_map: HashMap<String, ResolvedMaterial> = HashMap::new();
    let mut resolved: Vec<ResolvedMaterial> = Vec::new();
    for mesh in &scene.meshes {
        let r = lib.resolve(&mesh.name, &mesh.material_name);
        println!(
            "  • {} → albedo={} [{}]",
            mesh.name,
            r.texture_path.as_deref().unwrap_or("-"),
            r.source
        );
        mat_map.insert(mesh.name.clone(), r.clone());
        resolved.push(r);
    }
    (mat_map, resolved)
}

/// Bit 5a — flatten only.
pub fn run() {
    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║  ORC BIT 5a — Hub hill / sky locale weld                 ║");
    println!("╚══════════════════════════════════════════════════════════╝\n");
    let (scene, loaded, missing) = build_hub_scene();
    let draws = scene.flatten();
    let stats = scene.stats();
    println!(
        "\n◆ FLATTEN  nodes={} meshes={} draws={} verts={}",
        stats.nodes, stats.meshes, stats.draw_items, stats.total_verts
    );
    let out = telemetry_dir().join("orc_hub_weld.json");
    let _ = std::fs::create_dir_all(telemetry_dir());
    let body = json!({
        "version": "0.9.8",
        "bit": "5a",
        "locale": "hub-hill-sky",
        "loaded": loaded,
        "missing": missing,
        "draws": draws.iter().map(|d| json!({
            "mesh": d.mesh_name,
            "verts": d.vert_count,
            "inds": d.index_count,
        })).collect::<Vec<_>>(),
        "stats": {
            "nodes": stats.nodes,
            "meshes": stats.meshes,
            "draws": stats.draw_items,
            "verts": stats.total_verts,
        },
        "next": "--hub-gpu / --hub-live",
    });
    let _ = std::fs::write(&out, serde_json::to_string_pretty(&body).unwrap_or_default());
    println!("  ✓ wrote {}", out.display());
}

/// Bit 5b — encode + PNG juice + manager bind (no window).
pub fn run_gpu() {
    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║  ORC BIT 5b — Hub hill / sky → GPU encode + PNG          ║");
    println!("╚══════════════════════════════════════════════════════════╝\n");

    let (scene, loaded, missing) = build_hub_scene();
    let stats = scene.stats();
    println!(
        "\n◆ FLATTEN  draws={} verts={}",
        stats.draw_items, stats.total_verts
    );

    println!("\n◆ MATERIALS");
    let (mat_map, resolved) = resolve_materials(&scene);

    let (vbytes, ibytes, vcount, icount) = orc::bake_footprint(&scene);
    let mut seat = ManagerSeat::new();
    seat.bind_hub_bake(vbytes, ibytes, 1280, 720, stats.draw_items as u32);
    let managers_out = telemetry_dir().join("orc_managers_hub_bound.json");
    let _ = seat.write_telemetry(managers_out.clone());
    println!(
        "\n◆ MANAGERS  vb={vbytes}B ib={ibytes}B verts={vcount} idx={icount} → {}",
        managers_out.display()
    );

    let png = telemetry_dir().join("orc_hub_sky.png");
    println!("\n◆ ENCODE + PNG");
    let p5 = orc::encode_offscreen_ex(&scene, 12, &mat_map, Some(&png));
    if p5.ok {
        println!(
            "  GPU: {} ({})  {}x{}  verts={} draws={} tex={} nrm={}  {:.1}ms",
            p5.gpu,
            p5.backend,
            p5.width,
            p5.height,
            p5.verts,
            p5.draws,
            p5.textured_draws,
            p5.normal_draws,
            p5.encode_ms
        );
        if let Some(ref p) = p5.png {
            println!("  ✓ PNG {p}");
        }
    } else {
        println!("  ⚠ encode failed: {:?}", p5.error);
    }

    let out = telemetry_dir().join("orc_hub_gpu.json");
    let body = json!({
        "version": "0.9.8",
        "bit": "5b-juice",
        "locale": "hub-hill-sky",
        "loaded": loaded,
        "missing": missing,
        "stats": {
            "nodes": stats.nodes,
            "meshes": stats.meshes,
            "draws": stats.draw_items,
            "verts": stats.total_verts,
            "inds": stats.total_indices,
            "vb_bytes": vbytes,
            "ib_bytes": ibytes,
        },
        "managers": {
            "backend": seat.backend,
            "buffers": seat.buffers.len(),
            "textures": seat.textures.len(),
            "programs": seat.programs.len(),
        },
        "materials": resolved,
        "encode": p5,
        "law": "desk juice — Kenshi D3D11 still plays",
    });
    let _ = std::fs::write(&out, serde_json::to_string_pretty(&body).unwrap_or_default());
    println!("  ✓ wrote {}", out.display());
}

/// Bit 5c — full juice: encode + PNG + open live wgpu window with Hub DrawList.
pub fn run_live() {
    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║  ORC BIT 5c — HUB LIVE  ·  hill · stars · juice          ║");
    println!("╚══════════════════════════════════════════════════════════╝\n");

    let (scene, _loaded, _missing) = build_hub_scene();
    let stats = scene.stats();
    println!(
        "◆ scene draws={} verts={}",
        stats.draw_items, stats.total_verts
    );

    let (mat_map, _) = resolve_materials(&scene);
    let (vbytes, ibytes, _, _) = orc::bake_footprint(&scene);
    let mut seat = ManagerSeat::new();
    seat.bind_hub_bake(vbytes, ibytes, 1280, 720, stats.draw_items as u32);
    let _ = seat.write_telemetry(telemetry_dir().join("orc_managers_hub_bound.json"));

    let png = telemetry_dir().join("orc_hub_sky.png");
    let p5 = orc::encode_offscreen_ex(&scene, 12, &mat_map, Some(&png));
    println!(
        "◆ pre-window encode ok={} png={:?} {:.1}ms",
        p5.ok, p5.png, p5.encode_ms
    );

    let meshes = orc::scene_to_render_meshes(&scene);
    println!("◆ opening live window with {} baked draws…", meshes.len());
    println!("  (close the window when you've had a look at the Hub hill set)");
    render3d::run_orc_scene(meshes);
}

#[allow(dead_code)]
fn _path_str(p: &Path) -> &str {
    p.to_str().unwrap_or("")
}
