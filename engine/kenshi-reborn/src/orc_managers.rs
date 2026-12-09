//! Bit 4 — ORC resource manager seat (desk vocabulary).
//!
//! Law: Kenshi play still uses teacher D3D11 factories.
//! This module is the **redox sink** — Meitou-shaped handle layer, not GPL paste.
//! Bridge stamps `orc_managers.json` as `proxy-teacher` until wave 6d cutover.

use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct BufferHandle(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct TextureHandle(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct ProgramHandle(pub u64);

#[derive(Debug, Clone, Serialize)]
pub enum BufferKind {
    Vertex,
    Index,
    Uniform,
    Staging,
}

#[derive(Debug, Clone, Serialize)]
pub struct BufferDesc {
    pub kind: BufferKind,
    pub bytes: u64,
    pub label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TextureDesc {
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProgramDesc {
    pub stage: String,
    pub entry: String,
    pub label: String,
}

/// Neutral GPU resource layer (Meitou lesson: handles, not API objects in renderers).
#[derive(Debug, Default, Serialize)]
pub struct ManagerSeat {
    pub next_id: u64,
    pub buffers: HashMap<u64, BufferDesc>,
    pub textures: HashMap<u64, TextureDesc>,
    pub programs: HashMap<u64, ProgramDesc>,
    pub backend: String,
    pub law: String,
}

impl ManagerSeat {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            buffers: HashMap::new(),
            textures: HashMap::new(),
            programs: HashMap::new(),
            backend: "proxy-teacher".into(),
            law: "wave 6d will bind these handles to wgpu; today = vocabulary only".into(),
        }
    }

    fn alloc(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn create_buffer(&mut self, kind: BufferKind, bytes: u64, label: &str) -> BufferHandle {
        let id = self.alloc();
        self.buffers.insert(
            id,
            BufferDesc {
                kind,
                bytes,
                label: label.into(),
            },
        );
        BufferHandle(id)
    }

    pub fn create_texture(
        &mut self,
        width: u32,
        height: u32,
        format: &str,
        label: &str,
    ) -> TextureHandle {
        let id = self.alloc();
        self.textures.insert(
            id,
            TextureDesc {
                width,
                height,
                format: format.into(),
                label: label.into(),
            },
        );
        TextureHandle(id)
    }

    pub fn create_program(&mut self, stage: &str, entry: &str, label: &str) -> ProgramHandle {
        let id = self.alloc();
        self.programs.insert(
            id,
            ProgramDesc {
                stage: stage.into(),
                entry: entry.into(),
                label: label.into(),
            },
        );
        ProgramHandle(id)
    }

    pub fn seed_hub_sky_defaults(&mut self) {
        // Locale heat from Kevin's Hub hill / star stare — placeholder resources
        // ORC will bind when managers cut over.
        self.create_buffer(BufferKind::Vertex, 0, "hub-sky/terrain-vb");
        self.create_buffer(BufferKind::Index, 0, "hub-sky/terrain-ib");
        self.create_texture(1, 1, "rgba8", "hub-sky/starfield-stub");
        self.create_program("vs", "vs_main", "hub-sky/unlit-vs");
        self.create_program("fs", "fs_main", "hub-sky/unlit-fs");
        self.backend = "desk-seed-hub-hill-sky".into();
    }

    /// Bind real bake footprints from Hub Phase 5 (juice — not zero stubs).
    pub fn bind_hub_bake(
        &mut self,
        vert_bytes: u64,
        index_bytes: u64,
        width: u32,
        height: u32,
        draws: u32,
    ) {
        self.buffers.clear();
        self.textures.clear();
        self.programs.clear();
        self.next_id = 1;
        self.create_buffer(BufferKind::Vertex, vert_bytes, "hub-sky/baked-vb");
        self.create_buffer(BufferKind::Index, index_bytes, "hub-sky/baked-ib");
        self.create_buffer(
            BufferKind::Uniform,
            256 * draws.max(1) as u64,
            "hub-sky/per-draw-ubo",
        );
        self.create_texture(width, height, "rgba8unorm-srgb", "hub-sky/color-target");
        self.create_texture(width, height, "depth32float", "hub-sky/depth-target");
        self.create_program("vs", "vs_main", "hub-sky/mesh-vs");
        self.create_program("fs", "fs_main", "hub-sky/mesh-fs");
        self.backend = "wgpu-bound-hub-hill-sky".into();
        self.law = "handles sized from real Hub bake · still desk ORC, not Kenshi cutover".into();
    }

    pub fn write_telemetry(&self, path: PathBuf) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".into());
        std::fs::write(path, json)
    }
}

pub fn run_seed() {
    let mut seat = ManagerSeat::new();
    seat.seed_hub_sky_defaults();
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("telemetry")
        .join("orc_managers_desk.json");
    match seat.write_telemetry(out.clone()) {
        Ok(()) => println!("[ORC bit4] manager seat → {}", out.display()),
        Err(e) => println!("[ORC bit4] write failed: {e}"),
    }
    println!(
        "[ORC bit4] buffers={} textures={} programs={} backend={}",
        seat.buffers.len(),
        seat.textures.len(),
        seat.programs.len(),
        seat.backend
    );
}
