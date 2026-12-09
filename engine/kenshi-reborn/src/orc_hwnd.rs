//! Bit 3b — HWND → wgpu surface seat.
//!
//! Law: Kenshi D3D11 still owns the live game window.
//! This proves the **adoption path**: given an HWND (or a desk stand-in),
//! ORC can create a wgpu surface and present one clear frame.
//! When bridge `orc_window.json` / `ORC_HWND` is live, swap stand-in for real.

use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

fn telemetry_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("telemetry")
}

fn bridge_window_hint() -> Option<String> {
    let p = PathBuf::from(r"M:\SteamLibrary\steamapps\common\Kenshi\orc_window.json");
    if !p.is_file() {
        return None;
    }
    std::fs::read_to_string(p).ok()
}

struct SeatApp {
    window: Option<Arc<Window>>,
    done: bool,
    report: Option<serde_json::Value>,
}

impl ApplicationHandler for SeatApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("ORC HWND seat (desk stand-in)")
            .with_inner_size(winit::dpi::LogicalSize::new(960.0, 540.0));
        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("create HWND stand-in window"),
        );
        self.window = Some(window.clone());
        self.report = Some(prove_surface(window));
        self.done = true;
        event_loop.exit();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if matches!(event, WindowEvent::CloseRequested) {
            event_loop.exit();
        }
    }
}

fn prove_surface(window: Arc<Window>) -> serde_json::Value {
    let t0 = Instant::now();
    let wh = window.window_handle().ok().map(|h| format!("{:?}", h.as_raw()));
    let dh = window
        .display_handle()
        .ok()
        .map(|h| format!("{:?}", h.as_raw()));

    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN | wgpu::Backends::DX12,
        ..Default::default()
    });

    let surface = match instance.create_surface(window.clone()) {
        Ok(s) => s,
        Err(e) => {
            return json!({
                "ok": false,
                "error": format!("create_surface: {e}"),
                "window_handle": wh,
                "display_handle": dh,
                "ms": t0.elapsed().as_secs_f64() * 1000.0,
            });
        }
    };

    let adapter = match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: Some(&surface),
        force_fallback_adapter: false,
    })) {
        Some(a) => a,
        None => {
            return json!({
                "ok": false,
                "error": "no adapter for surface",
                "window_handle": wh,
                "ms": t0.elapsed().as_secs_f64() * 1000.0,
            });
        }
    };
    let info = adapter.get_info();
    let (device, queue) = match pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("ORC-HWND-seat"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: wgpu::MemoryHints::Performance,
        },
        None,
    )) {
        Ok(p) => p,
        Err(e) => {
            return json!({
                "ok": false,
                "error": format!("device: {e}"),
                "gpu": info.name,
                "backend": format!("{:?}", info.backend),
                "ms": t0.elapsed().as_secs_f64() * 1000.0,
            });
        }
    };

    let size = window.inner_size();
    let width = size.width.max(1);
    let height = size.height.max(1);
    let caps = surface.get_capabilities(&adapter);
    let format = caps
        .formats
        .iter()
        .copied()
        .find(|f| f.is_srgb())
        .unwrap_or(caps.formats[0]);
    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width,
        height,
        present_mode: wgpu::PresentMode::Fifo,
        alpha_mode: caps.alpha_modes[0],
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
    };
    surface.configure(&device, &config);

    let frame = match surface.get_current_texture() {
        Ok(f) => f,
        Err(e) => {
            return json!({
                "ok": false,
                "error": format!("get_current_texture: {e}"),
                "gpu": info.name,
                "backend": format!("{:?}", info.backend),
                "width": width,
                "height": height,
                "ms": t0.elapsed().as_secs_f64() * 1000.0,
            });
        }
    };
    let view = frame
        .texture
        .create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("orc-hwnd-clear"),
    });
    {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("orc-hwnd-sky"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                ops: wgpu::Operations {
                    // night-sky clear — Hub hill stare
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.02,
                        g: 0.03,
                        b: 0.08,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
        });
    }
    queue.submit(Some(encoder.finish()));
    frame.present();

    json!({
        "ok": true,
        "bit": "3b",
        "seat": "hwnd-wgpu",
        "mode": "desk-stand-in",
        "law": "prove surface+present; swap stand-in for Kenshi HWND when ORC_WINDOW live",
        "gpu": info.name,
        "backend": format!("{:?}", info.backend),
        "format": format!("{:?}", format),
        "width": width,
        "height": height,
        "window_handle": wh,
        "display_handle": dh,
        "bridge_window_hint": bridge_window_hint(),
        "env_ORC_HWND": std::env::var("ORC_HWND").ok(),
        "priority_locale": "hub-hill-sky",
        "ms": t0.elapsed().as_secs_f64() * 1000.0,
        "next": "create_surface from real Kenshi HWND via bridge orc_adopted_window",
    })
}

pub fn run() {
    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║  ORC BIT 3b — HWND → wgpu surface seat                   ║");
    println!("╚══════════════════════════════════════════════════════════╝\n");

    if let Some(hint) = bridge_window_hint() {
        println!("  bridge orc_window.json present ({} bytes)", hint.len());
    } else {
        println!("  bridge orc_window.json absent — using desk stand-in HWND");
    }
    if let Ok(h) = std::env::var("ORC_HWND") {
        println!("  ORC_HWND={h} (raw adopt path reserved; stand-in used for prove)");
    }

    let event_loop = EventLoop::new().expect("event loop");
    let mut app = SeatApp {
        window: None,
        done: false,
        report: None,
    };
    let _ = event_loop.run_app(&mut app);

    let report = app.report.unwrap_or_else(|| {
        json!({
            "ok": false,
            "error": "no report (window never resumed)",
        })
    });
    let ok = report.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
    if ok {
        println!(
            "  ✓ surface+present  {} ({})  {}x{}  {:.1}ms",
            report.get("gpu").and_then(|v| v.as_str()).unwrap_or("?"),
            report
                .get("backend")
                .and_then(|v| v.as_str())
                .unwrap_or("?"),
            report.get("width").and_then(|v| v.as_u64()).unwrap_or(0),
            report.get("height").and_then(|v| v.as_u64()).unwrap_or(0),
            report.get("ms").and_then(|v| v.as_f64()).unwrap_or(0.0)
        );
    } else {
        println!("  × {}", report.get("error").unwrap_or(&json!("unknown")));
    }

    let out = telemetry_dir().join("orc_hwnd_seat.json");
    let _ = std::fs::create_dir_all(telemetry_dir());
    let _ = std::fs::write(
        &out,
        serde_json::to_string_pretty(&report).unwrap_or_default(),
    );
    println!("  ✓ wrote {}", out.display());
}
