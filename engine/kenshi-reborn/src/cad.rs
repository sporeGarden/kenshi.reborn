//! Live CAD plate. Zone steps on the Kenshi sheet. Longitudes stay on the HUD.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const PLATE: &str = r"C:\Users\mokke\Desktop\KenshiReborn\data\planner\cad-overlay.json";
const TOWNS: &str = r"C:\Users\mokke\Desktop\KenshiReborn\data\planner\hud-towns.json";
const MESH: &str = r"C:\Users\mokke\Desktop\KenshiReborn\data\planner\hud-mesh.json";

#[derive(Debug, Deserialize)]
struct Plate {
    name: String,
    law: String,
    #[serde(default)]
    layers: BTreeMap<String, Layer>,
}

#[derive(Debug, Deserialize)]
struct Layer {
    #[serde(default)]
    features: Vec<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct TownFile {
    law: String,
    #[serde(default)]
    towns: Vec<Town>,
}

#[derive(Debug, Deserialize)]
struct Town {
    name: String,
    #[serde(default)]
    zx: Option<f64>,
    #[serde(default)]
    zy: Option<f64>,
    #[serde(default)]
    role: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MeshFile {
    law: String,
    #[serde(default)]
    prints: Vec<serde_json::Value>,
    #[serde(default)]
    anchors: Vec<serde_json::Value>,
}

pub fn plate_line(text: &str) -> Result<String, String> {
    let plate: Plate = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let layers = plate
        .layers
        .iter()
        .map(|(id, layer)| format!("{id} {}", layer.features.len()))
        .collect::<Vec<_>>()
        .join(", ");
    Ok(format!(
        "{name}. {law} Layers: {layers}.",
        name = plate.name,
        law = plate.law
    ))
}

pub fn town_line(text: &str) -> Result<String, String> {
    let file: TownFile = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let mut placed = Vec::new();
    let mut open = Vec::new();
    for town in &file.towns {
        match (town.zx, town.zy) {
            (Some(x), Some(y)) => placed.push(format!("{} at zone {:.0},{:.0}", town.name, x, y)),
            _ => open.push(town.name.clone()),
        }
    }
    let zero = file
        .towns
        .iter()
        .find(|t| t.role.as_deref() == Some("mark-zero"))
        .map(|t| format!("{} is mark zero and has no zone pair.", t.name))
        .unwrap_or_default();
    Ok(format!(
        "{law} Placed: {placed}. Waiting: {open}. {zero} A zone-step has no length in metres.",
        law = file.law,
        placed = if placed.is_empty() { "none".into() } else { placed.join("; ") },
        open = if open.is_empty() { "none".into() } else { open.join(", ") },
    ))
}

pub fn mesh_line(text: &str) -> Result<String, String> {
    let file: MeshFile = serde_json::from_str(text).map_err(|e| e.to_string())?;
    Ok(format!(
        "{law} {prints} public prints and {anchors} anchors. Their longitudes stay on the HUD.",
        law = file.law,
        prints = file.prints.len(),
        anchors = file.anchors.len(),
    ))
}

pub fn run() {
    println!("Kenshi CAD. The plate is zone space. The HUD longitudes stay on the HUD.");
    for (label, path) in [("plate", PLATE), ("towns", TOWNS), ("mesh", MESH)] {
        let text = match fs::read_to_string(Path::new(path)) {
            Ok(text) => text,
            Err(err) => {
                println!("  {label}: {path} ({err})");
                continue;
            }
        };
        let line = match label {
            "plate" => plate_line(&text),
            "towns" => town_line(&text),
            _ => mesh_line(&text),
        };
        match line {
            Ok(line) => println!("  {line}"),
            Err(err) => println!("  {label}: {err}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plate_counts_labels_without_geometry() {
        let line = plate_line(
            r#"{"name":"kenshi-world","law":"No longitude.","layers":{"cities":{"name":"Cities","features":[{},{}]},"sea":{"name":"Sea","features":[]}}}"#,
        )
        .unwrap();
        assert!(line.contains("kenshi-world"));
        assert!(line.contains("cities 2"));
        assert!(line.contains("sea 0"));
    }

    #[test]
    fn towns_keep_zone_pairs_and_the_open_names() {
        let line = town_line(
            r#"{"law":"public index","towns":[{"name":"Rebirth","role":"mark-zero"},{"name":"The Hub","zx":20,"zy":32},{"name":"Arach","kind":"pin"}]}"#,
        )
        .unwrap();
        assert!(line.contains("The Hub at zone 20,32"));
        assert!(line.contains("Rebirth is mark zero"));
        assert!(line.contains("Arach"));
        assert!(line.contains("no length in metres"));
    }

    #[test]
    fn mesh_counts_without_reading_a_coordinate() {
        let line = mesh_line(r#"{"law":"WLAN is not painted.","prints":[{},{}],"anchors":[{}]}"#).unwrap();
        assert!(line.contains("2 public prints"));
        assert!(line.contains("1 anchors"));
        assert!(!line.contains("lat"));
    }
}
