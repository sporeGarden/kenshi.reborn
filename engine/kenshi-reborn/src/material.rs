//! Ogre `.material` absorb + Kenshi texture resolve.
//!
//! Teachers: stock Ogre scripts · Meitou format docs (learn, don't paste GPL).
//! Most animal meshes name `StaticObject` — albedo lives beside meshes in
//! `data/animal/textures/*_diffuse*.dds` and is bound at runtime. We resolve both.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub struct MaterialPass {
    pub ambient: [f32; 4],
    pub diffuse: [f32; 4],
    pub specular: [f32; 4],
    pub shininess: f32,
    pub textures: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct MaterialDef {
    pub name: String,
    pub source: PathBuf,
    pub pass: MaterialPass,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ResolvedMaterial {
    pub material_name: String,
    pub mesh_name: String,
    pub diffuse: [f32; 4],
    pub ambient: [f32; 4],
    pub texture_path: Option<String>,
    pub normal_path: Option<String>,
    pub texture_kind: String,
    pub source: String,
    pub loaded: bool,
    pub normal_loaded: bool,
    pub width: u32,
    pub height: u32,
    pub normal_width: u32,
    pub normal_height: u32,
}

#[derive(Debug, Default)]
pub struct MaterialLib {
    pub by_name: HashMap<String, MaterialDef>,
    pub texture_roots: Vec<PathBuf>,
    pub texture_index: HashMap<String, PathBuf>, // lowercase filename → path
}

impl MaterialLib {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn kenshi_defaults() -> Self {
        let root = PathBuf::from(r"M:\SteamLibrary\steamapps\common\Kenshi");
        let mut lib = Self::new();
        lib.texture_roots = vec![
            root.join(r"data\animal\textures"),
            root.join(r"data\materials"),
            root.join(r"data\meshes"),
            root.join(r"data\buildings"),
            root.join(r"data\nature"),
            root.join(r"data\items"),
            root.join(r"data\character"),
        ];
        let mat_roots = [
            root.join(r"data\materials"),
            root.join(r"data\animal\meshes"),
            root.join(r"data\buildings"),
        ];
        for r in &mat_roots {
            lib.scan_materials(r);
        }
        lib.index_textures();
        lib
    }

    pub fn scan_materials(&mut self, root: &Path) {
        let walker = walkdir_material(root);
        for path in walker {
            if let Ok(defs) = parse_material_file(&path) {
                for d in defs {
                    self.by_name.insert(d.name.clone(), d);
                }
            }
        }
    }

    pub fn index_textures(&mut self) {
        self.texture_index.clear();
        for root in &self.texture_roots {
            if !root.is_dir() {
                continue;
            }
            let Ok(rd) = fs::read_dir(root) else {
                continue;
            };
            for e in rd.flatten() {
                let p = e.path();
                let ext = p
                    .extension()
                    .and_then(|x| x.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if !matches!(ext.as_str(), "dds" | "png" | "tga" | "jpg" | "jpeg" | "bmp") {
                    continue;
                }
                if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                    self.texture_index
                        .entry(name.to_ascii_lowercase())
                        .or_insert(p);
                }
            }
            // one level deeper
            if let Ok(rd) = fs::read_dir(root) {
                for e in rd.flatten() {
                    let sub = e.path();
                    if !sub.is_dir() {
                        continue;
                    }
                    if let Ok(rd2) = fs::read_dir(&sub) {
                        for e2 in rd2.flatten() {
                            let p = e2.path();
                            let ext = p
                                .extension()
                                .and_then(|x| x.to_str())
                                .unwrap_or("")
                                .to_ascii_lowercase();
                            if !matches!(ext.as_str(), "dds" | "png" | "tga" | "jpg" | "jpeg") {
                                continue;
                            }
                            if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                                self.texture_index
                                    .entry(name.to_ascii_lowercase())
                                    .or_insert(p);
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn resolve(&self, mesh_name: &str, material_name: &str) -> ResolvedMaterial {
        let mut diffuse = [0.65, 0.55, 0.40, 1.0];
        let mut ambient = [0.35, 0.30, 0.25, 1.0];
        let mut source = "heuristic".to_string();
        let mut texture_path: Option<PathBuf> = None;

        // Kenshi animals mostly stamp StaticObject / default* — albedo is runtime-bound.
        // Prefer mesh-stem → *_diffuse before deferred script placeholders (black.dds).
        let runtime_mat = is_runtime_material(material_name);
        let procedural = material_name == "procedural" || mesh_name == "marker" || mesh_name == "placeholder";

        if !runtime_mat && !procedural {
            if let Some(def) = self.by_name.get(material_name) {
                diffuse = def.pass.diffuse;
                ambient = def.pass.ambient;
                source = format!("script:{}", def.source.display());
                for tex in &def.pass.textures {
                    if is_placeholder_tex(tex) {
                        continue;
                    }
                    if let Some(p) = self.find_texture(tex) {
                        texture_path = Some(p);
                        break;
                    }
                }
            }
        }

        if texture_path.is_none() && !procedural {
            if let Some(p) = self.heuristic_diffuse(mesh_name) {
                texture_path = Some(p);
                if source == "heuristic" || runtime_mat {
                    source = "mesh-stem→texture".into();
                } else {
                    source = format!("{source}+mesh-stem");
                }
            }
        }

        let mut normal_path: Option<PathBuf> = None;
        if !procedural {
            normal_path = self.heuristic_normal(mesh_name);
        }

        let mut loaded = false;
        let mut width = 0u32;
        let mut height = 0u32;
        let mut texture_kind = "none".into();
        if let Some(ref p) = texture_path {
            texture_kind = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("?")
                .to_ascii_lowercase();
            if let Ok(img) = load_rgba8(p) {
                loaded = true;
                width = img.0;
                height = img.1;
            }
        }

        let mut normal_loaded = false;
        let mut normal_width = 0u32;
        let mut normal_height = 0u32;
        if let Some(ref p) = normal_path {
            if let Ok(img) = load_rgba8(p) {
                normal_loaded = true;
                normal_width = img.0;
                normal_height = img.1;
            }
        }

        ResolvedMaterial {
            material_name: material_name.into(),
            mesh_name: mesh_name.into(),
            diffuse,
            ambient,
            texture_path: texture_path.map(|p| p.display().to_string()),
            normal_path: normal_path.map(|p| p.display().to_string()),
            texture_kind,
            source,
            loaded,
            normal_loaded,
            width,
            height,
            normal_width,
            normal_height,
        }
    }

    fn find_texture(&self, name: &str) -> Option<PathBuf> {
        let key = Path::new(name)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(name)
            .to_ascii_lowercase();
        if let Some(p) = self.texture_index.get(&key) {
            return Some(p.clone());
        }
        // try swapping extension
        let stem = Path::new(&key)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(&key);
        for ext in ["dds", "png", "tga", "jpg"] {
            let alt = format!("{stem}.{ext}");
            if let Some(p) = self.texture_index.get(&alt) {
                return Some(p.clone());
            }
        }
        None
    }

    fn heuristic_diffuse(&self, mesh_name: &str) -> Option<PathBuf> {
        self.heuristic_map(mesh_name, MapKind::Diffuse)
    }

    fn heuristic_normal(&self, mesh_name: &str) -> Option<PathBuf> {
        self.heuristic_map(mesh_name, MapKind::Normal)
    }

    fn heuristic_map(&self, mesh_name: &str, kind: MapKind) -> Option<PathBuf> {
        let stem = normalize_stem(mesh_name);
        if stem.len() < 3 {
            return None;
        }
        let mut best: Option<(i32, PathBuf)> = None;
        for (fname, path) in &self.texture_index {
            let fstem = Path::new(fname)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(fname)
                .to_ascii_lowercase();
            let fstem_n = normalize_stem(&fstem);
            if !fstem_n.contains(&stem) && !stem.contains(&fstem_n) {
                let overlap = token_overlap(&stem, &fstem_n);
                if overlap < 1 {
                    continue;
                }
            }
            let mut score = 0i32;
            if fstem_n.contains(&stem) || stem.contains(&fstem_n) {
                score += 10;
            }
            score += token_overlap(&stem, &fstem_n) * 3;
            let is_diff =
                fname.contains("diffuse") || fname.contains("_dif") || fname.contains("_d.");
            let is_norm =
                fname.contains("normal") || fname.contains("_nml") || fname.contains("_n.");
            match kind {
                MapKind::Diffuse => {
                    if is_diff {
                        score += 8;
                    }
                    if is_norm {
                        score -= 20;
                    }
                }
                MapKind::Normal => {
                    if is_norm {
                        score += 8;
                    }
                    if is_diff {
                        score -= 20;
                    }
                }
            }
            if fname.contains("hi") {
                score += 1;
            }
            match &best {
                None => best = Some((score, path.clone())),
                Some((s, _)) if score > *s => best = Some((score, path.clone())),
                _ => {}
            }
        }
        best.filter(|(s, _)| *s >= 8).map(|(_, p)| p)
    }
}

#[derive(Clone, Copy)]
enum MapKind {
    Diffuse,
    Normal,
}

fn is_runtime_material(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    matches!(
        n.as_str(),
        "staticobject"
            | "default"
            | "defaultmat"
            | "07-default"
            | "09-default"
            | "material#26"
    ) || n.starts_with("material#")
}

fn is_placeholder_tex(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    matches!(
        n.as_str(),
        "black.dds" | "white.dds" | "flat.dds" | "nothing.dds" | "bloody.png"
    )
}

fn normalize_stem(s: &str) -> String {
    let mut out = String::new();
    for c in s.to_ascii_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        }
    }
    // strip trailing digits (antilop250 → antilop)
    while out.chars().last().is_some_and(|c| c.is_ascii_digit()) {
        out.pop();
    }
    out = out.replace("nolod", "");
    out
}

fn token_overlap(a: &str, b: &str) -> i32 {
    // crude: shared prefix length / 3
    let n = a
        .chars()
        .zip(b.chars())
        .take_while(|(x, y)| x == y)
        .count();
    (n / 3) as i32
}

fn walkdir_material(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>, depth: u32) {
        if depth > 6 {
            return;
        }
        let Ok(rd) = fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out, depth + 1);
            } else if p.extension().and_then(|x| x.to_str()) == Some("material") {
                out.push(p);
            }
        }
    }
    if root.is_file() {
        out.push(root.to_path_buf());
    } else {
        walk(root, &mut out, 0);
    }
    out
}

/// Pragmatic Ogre material script parser (Meitou-documented line model, subset).
pub fn parse_material_file(path: &Path) -> Result<Vec<MaterialDef>, String> {
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut defs = Vec::new();
    let mut lines = raw.lines().map(|l| strip_comment(l).trim().to_string());

    while let Some(line) = next_nonempty(&mut lines) {
        if !line.starts_with("material ") {
            continue;
        }
        let name = line
            .trim_start_matches("material ")
            .split_whitespace()
            .next()
            .unwrap_or("unnamed")
            .trim_matches('"')
            .to_string();
        // expect {
        let mut pass = MaterialPass {
            ambient: [1.0, 1.0, 1.0, 1.0],
            diffuse: [1.0, 1.0, 1.0, 1.0],
            specular: [0.0, 0.0, 0.0, 1.0],
            shininess: 0.0,
            textures: Vec::new(),
        };
        let mut depth = 0i32;
        // if same line has { count it
        depth += line.matches('{').count() as i32;
        depth -= line.matches('}').count() as i32;
        if depth == 0 {
            // next line should open
            if let Some(l) = next_nonempty(&mut lines) {
                depth += l.matches('{').count() as i32;
                depth -= l.matches('}').count() as i32;
            }
        }
        while depth > 0 {
            let Some(l) = next_nonempty(&mut lines) else {
                break;
            };
            depth += l.matches('{').count() as i32;
            depth -= l.matches('}').count() as i32;
            let parts: Vec<&str> = l.split_whitespace().collect();
            if parts.is_empty() {
                continue;
            }
            match parts[0] {
                "ambient" => {
                    if let Some(c) = parse_color(&parts[1..]) {
                        pass.ambient = c;
                    }
                }
                "diffuse" => {
                    if let Some(c) = parse_color(&parts[1..]) {
                        pass.diffuse = c;
                    }
                }
                "specular" => {
                    if parts.len() >= 5 {
                        if let (Some(c), Ok(sh)) = (
                            parse_color(&parts[1..5.min(parts.len())]),
                            parts.last().unwrap_or(&"0").parse::<f32>(),
                        ) {
                            pass.specular = c;
                            pass.shininess = sh;
                        }
                    }
                }
                "texture" => {
                    if let Some(t) = parts.get(1) {
                        pass.textures.push(t.trim_matches('"').to_string());
                    }
                }
                _ => {}
            }
        }
        defs.push(MaterialDef {
            name,
            source: path.to_path_buf(),
            pass,
        });
    }
    Ok(defs)
}

fn strip_comment(line: &str) -> &str {
    // Ogre: // starts comment between tokens; good enough for base scripts
    match line.find("//") {
        Some(i) => &line[..i],
        None => line,
    }
}

fn next_nonempty(
    lines: &mut impl Iterator<Item = String>,
) -> Option<String> {
    for l in lines {
        if !l.is_empty() {
            return Some(l);
        }
    }
    None
}

fn parse_color(parts: &[&str]) -> Option<[f32; 4]> {
    if parts.is_empty() || parts[0] == "vertexcolour" {
        return None;
    }
    let r: f32 = parts.first()?.parse().ok()?;
    let g: f32 = parts.get(1)?.parse().ok()?;
    let b: f32 = parts.get(2)?.parse().ok()?;
    let a: f32 = parts.get(3).and_then(|x| x.parse().ok()).unwrap_or(1.0);
    Some([r, g, b, a])
}

/// RGBA8 image: (w, h, pixels)
pub type RgbaImage = (u32, u32, Vec<u8>);

pub fn load_rgba8(path: &Path) -> Result<RgbaImage, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "dds" {
        return load_dds_rgba8(path);
    }
    let img = image::open(path).map_err(|e| e.to_string())?.to_rgba8();
    Ok((img.width(), img.height(), img.into_raw()))
}

fn load_dds_rgba8(path: &Path) -> Result<RgbaImage, String> {
    let data = fs::read(path).map_err(|e| e.to_string())?;
    if data.len() < 128 || &data[0..4] != b"DDS " {
        return Err("not DDS".into());
    }
    let height = u32::from_le_bytes(data[12..16].try_into().unwrap());
    let width = u32::from_le_bytes(data[16..20].try_into().unwrap());
    let fourcc = &data[84..88];
    let header_end = 128usize;
    // DX10 header extension
    let (fourcc, payload) = if fourcc == b"DX10" {
        if data.len() < 148 {
            return Err("truncated DX10".into());
        }
        // dxgi format at offset 128
        let fmt = u32::from_le_bytes(data[128..132].try_into().unwrap());
        let payload = &data[148..];
        let tag = match fmt {
            71 => b"DXT1".as_slice(), // BC1
            77 => b"DXT5".as_slice(), // BC3
            _ => return Err(format!("unsupported DXGI {fmt}")),
        };
        (tag, payload)
    } else {
        (fourcc, &data[header_end..])
    };

    match fourcc {
        b"DXT1" => Ok((width, height, decode_dxt1(payload, width, height)?)),
        b"DXT3" | b"DXT5" => Ok((width, height, decode_dxt5(payload, width, height)?)),
        _ => Err(format!(
            "unsupported DDS {:?}",
            String::from_utf8_lossy(fourcc)
        )),
    }
}

fn decode_dxt1(data: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    let bw = width.div_ceil(4);
    let bh = height.div_ceil(4);
    let need = (bw * bh * 8) as usize;
    if data.len() < need {
        return Err("DXT1 truncated".into());
    }
    let mut out = vec![0u8; (width * height * 4) as usize];
    let mut off = 0usize;
    for by in 0..bh {
        for bx in 0..bw {
            let block = &data[off..off + 8];
            off += 8;
            let colors = dxt_colors(block);
            let bits = u32::from_le_bytes(block[4..8].try_into().unwrap());
            for py in 0..4 {
                for px in 0..4 {
                    let x = bx * 4 + px;
                    let y = by * 4 + py;
                    if x >= width || y >= height {
                        continue;
                    }
                    let idx = ((bits >> (2 * (py * 4 + px))) & 3) as usize;
                    let c = colors[idx];
                    let o = ((y * width + x) * 4) as usize;
                    out[o..o + 4].copy_from_slice(&c);
                }
            }
        }
    }
    Ok(out)
}

fn decode_dxt5(data: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    let bw = width.div_ceil(4);
    let bh = height.div_ceil(4);
    let need = (bw * bh * 16) as usize;
    if data.len() < need {
        return Err("DXT5 truncated".into());
    }
    let mut out = vec![0u8; (width * height * 4) as usize];
    let mut off = 0usize;
    for by in 0..bh {
        for bx in 0..bw {
            let alpha_block = &data[off..off + 8];
            let color_block = &data[off + 8..off + 16];
            off += 16;
            let alphas = dxt5_alphas(alpha_block);
            let colors = dxt_colors(color_block);
            let bits = u32::from_le_bytes(color_block[4..8].try_into().unwrap());
            let mut alpha_bits: u64 = 0;
            for i in 0..6 {
                alpha_bits |= (alpha_block[2 + i] as u64) << (8 * i);
            }
            for py in 0..4 {
                for px in 0..4 {
                    let x = bx * 4 + px;
                    let y = by * 4 + py;
                    if x >= width || y >= height {
                        continue;
                    }
                    let pi = py * 4 + px;
                    let cidx = ((bits >> (2 * pi)) & 3) as usize;
                    let aidx = ((alpha_bits >> (3 * pi)) & 7) as usize;
                    let mut c = colors[cidx];
                    c[3] = alphas[aidx];
                    let o = ((y * width + x) * 4) as usize;
                    out[o..o + 4].copy_from_slice(&c);
                }
            }
        }
    }
    Ok(out)
}

fn dxt_colors(block: &[u8]) -> [[u8; 4]; 4] {
    let c0 = u16::from_le_bytes(block[0..2].try_into().unwrap());
    let c1 = u16::from_le_bytes(block[2..4].try_into().unwrap());
    let rgb = |c: u16| -> [u8; 4] {
        let r = ((c >> 11) & 0x1F) as u8;
        let g = ((c >> 5) & 0x3F) as u8;
        let b = (c & 0x1F) as u8;
        [
            (r as u16 * 255 / 31) as u8,
            (g as u16 * 255 / 63) as u8,
            (b as u16 * 255 / 31) as u8,
            255,
        ]
    };
    let a = rgb(c0);
    let b = rgb(c1);
    let lerp = |x: [u8; 4], y: [u8; 4], n: u16, d: u16| -> [u8; 4] {
        [
            ((x[0] as u16 * n + y[0] as u16 * (d - n)) / d) as u8,
            ((x[1] as u16 * n + y[1] as u16 * (d - n)) / d) as u8,
            ((x[2] as u16 * n + y[2] as u16 * (d - n)) / d) as u8,
            255,
        ]
    };
    if c0 > c1 {
        [a, b, lerp(a, b, 2, 3), lerp(a, b, 1, 3)]
    } else {
        [a, b, lerp(a, b, 1, 2), [0, 0, 0, 0]]
    }
}

fn dxt5_alphas(block: &[u8]) -> [u8; 8] {
    let a0 = block[0];
    let a1 = block[1];
    let mut a = [0u8; 8];
    a[0] = a0;
    a[1] = a1;
    if a0 > a1 {
        for i in 1..=6 {
            a[i + 1] = (((7 - i) as u16 * a0 as u16 + i as u16 * a1 as u16) / 7) as u8;
        }
    } else {
        for i in 1..=4 {
            a[i + 1] = (((5 - i) as u16 * a0 as u16 + i as u16 * a1 as u16) / 5) as u8;
        }
        a[6] = 0;
        a[7] = 255;
    }
    a
}

/// CLI / ORC stamp helper
pub fn absorb_report(mesh_name: &str, material_name: &str) -> serde_json::Value {
    let lib = MaterialLib::kenshi_defaults();
    let resolved = lib.resolve(mesh_name, material_name);
    serde_json::json!({
        "scripts_indexed": lib.by_name.len(),
        "textures_indexed": lib.texture_index.len(),
        "resolved": resolved,
        "law": "Ogre scripts + Meitou material model; StaticObject → stem heuristic",
    })
}
