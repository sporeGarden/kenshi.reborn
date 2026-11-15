// mercator.rs — Network Mercator Projection
// Renders the ENTIRE Gaia network as a 3D world map using the KenshiReborn engine.
// Two houses = two continents. Gates = cities. Connections = roads.
// The network IS the game world.

use crate::mesh3d::MeshData;
use crate::render3d;

pub fn build_network_world() -> (Vec<(MeshData, [f32; 3], f32)>, usize) {
    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║  GAIA NETWORK MERCATOR — Wave 245                      ║");
    println!("║  Two Houses · One Organism · /22 Flat Mesh             ║");
    println!("║  RTX 5090 · Vulkan · Sovereign Cartography            ║");
    println!("╚══════════════════════════════════════════════════════════╝\n");

    let mut world: Vec<(MeshData, [f32; 3], f32)> = Vec::new();

    // === GEOGRAPHY ===
    // House 1 (4422 Southgate) = North Pole / Brain Side → positive Z
    // House 2 (641 Samantha)   = South Pole / Extension  → negative Z
    // 10G fiber spine connects them along Z axis
    // WAN/Internet = sky dome above
    // ATT modem = the edge of the world

    let house1_z = 8.0f32;  // North Pole
    let house2_z = -8.0f32; // South Pole
    let spine_y = 0.0f32;   // Ground plane
    let wan_y = 12.0f32;    // Sky layer

    // === GATE NODES ===
    // Each gate is a procedural shape: sphere for alive, cube for dead, octahedron for special

    struct GateSpec {
        name: &'static str,
        ip_last: u8,
        x: f32, y: f32, z: f32,
        size: f32,
        r: f32, g: f32, b: f32,
        shape: Shape,
        alive: bool,
    }

    #[derive(Clone, Copy)]
    enum Shape { Sphere, Cube, Octahedron, Diamond }

    let gates = vec![
        // === HOUSE 1 — Brain Side (positive Z) ===
        GateSpec { name: "northGate",  ip_last: 147, x: 0.0,  y: 1.5, z: house1_z + 2.0,
            size: 2.0, r: 0.2, g: 0.8, b: 1.0, shape: Shape::Diamond, alive: true },
        GateSpec { name: "eastGate",   ip_last: 244, x: -4.0, y: 0.5, z: house1_z,
            size: 1.8, r: 1.0, g: 0.6, b: 0.1, shape: Shape::Octahedron, alive: true },
        GateSpec { name: "ironGate",   ip_last: 237, x: 4.0,  y: 0.5, z: house1_z - 1.0,
            size: 1.6, r: 0.7, g: 0.7, b: 0.8, shape: Shape::Cube, alive: true },
        GateSpec { name: "southGate",  ip_last: 148, x: 2.0,  y: 0.0, z: house1_z - 2.0,
            size: 1.4, r: 0.0, g: 0.9, b: 0.4, shape: Shape::Sphere, alive: true },
        GateSpec { name: "sporeGate",  ip_last: 3,   x: -2.0, y: 0.0, z: house1_z - 2.0,
            size: 1.0, r: 0.5, g: 0.8, b: 0.3, shape: Shape::Sphere, alive: true },
        GateSpec { name: "deckGate",   ip_last: 203, x: -5.0, y: -0.5, z: house1_z - 1.5,
            size: 0.8, r: 0.3, g: 0.3, b: 0.6, shape: Shape::Cube, alive: true },

        // === HOUSE 2 — South Pole (negative Z) ===
        GateSpec { name: "swiftGate",  ip_last: 100, x: 0.0,  y: 1.0, z: house2_z + 2.0,
            size: 1.5, r: 0.9, g: 0.9, b: 0.2, shape: Shape::Diamond, alive: true },
        GateSpec { name: "frameGate",  ip_last: 181, x: -3.0, y: 0.0, z: house2_z,
            size: 1.0, r: 0.8, g: 0.2, b: 0.8, shape: Shape::Octahedron, alive: true },
        GateSpec { name: "graftGate",  ip_last: 107, x: 3.0,  y: 0.0, z: house2_z,
            size: 1.2, r: 0.6, g: 0.6, b: 0.6, shape: Shape::Sphere, alive: false },
        GateSpec { name: "grapheneGate", ip_last: 159, x: 1.5, y: 2.0, z: 0.0,
            size: 0.8, r: 0.0, g: 1.0, b: 0.5, shape: Shape::Diamond, alive: true },

        // === INFRASTRUCTURE ===
        GateSpec { name: "Router",     ip_last: 1,   x: 0.0,  y: 3.0, z: house1_z + 4.0,
            size: 1.0, r: 0.4, g: 0.4, b: 0.4, shape: Shape::Cube, alive: true },
        GateSpec { name: "MikroTik",   ip_last: 2,   x: -1.5, y: 2.5, z: house1_z + 3.0,
            size: 0.6, r: 0.3, g: 0.3, b: 0.3, shape: Shape::Cube, alive: true },
        GateSpec { name: "JetStream",  ip_last: 111, x: 0.0,  y: 2.0, z: 0.0,
            size: 0.8, r: 0.2, g: 0.5, b: 0.7, shape: Shape::Cube, alive: true },
        GateSpec { name: "ATT_Modem",  ip_last: 254, x: 0.0,  y: wan_y, z: house1_z + 6.0,
            size: 1.2, r: 0.1, g: 0.3, b: 0.6, shape: Shape::Cube, alive: true },
    ];

    println!("◆ GENERATING {} GATE NODES\n", gates.len());

    for gate in &gates {
        let mesh = match gate.shape {
            Shape::Sphere => gen_sphere(gate.name, 12, 8),
            Shape::Cube => gen_cube(gate.name),
            Shape::Octahedron => gen_octahedron(gate.name),
            Shape::Diamond => gen_diamond(gate.name),
        };

        let alpha = if gate.alive { 1.0 } else { 0.4 };
        let status = if gate.alive { "ALIVE" } else { "DOWN" };
        println!("  {} .{:<3} ({:.0},{:.0},{:.0}) {} [{:.1},{:.1},{:.1}]",
            gate.name, gate.ip_last, gate.x, gate.y, gate.z, status, gate.r, gate.g, gate.b);

        // Tint the mesh normals to encode color (reuses the gate node shader trick)
        let mut colored = mesh;
        for n in colored.normals.iter_mut() {
            *n = [99.0, gate.r * 10.0 * alpha, gate.g * 10.0 * alpha];
        }

        world.push((colored, [gate.x, gate.y, gate.z], gate.size));
    }

    // === CONNECTION LINES (as thin box meshes) ===
    println!("\n◆ GENERATING CONNECTIONS\n");

    let connections: Vec<(&str, [f32;3], [f32;3], [f32;3])> = vec![
        // 10G fiber spine — the backbone
        ("10G_Fiber", [0.0, 2.0, house1_z + 3.0], [0.0, 2.0, house2_z + 2.0], [0.0, 0.8, 1.0]),
        // Router → ATT Modem (WAN uplink)
        ("WAN_Uplink", [0.0, 3.0, house1_z + 4.0], [0.0, wan_y, house1_z + 6.0], [0.1, 0.3, 0.6]),
        // Router → MikroTik
        ("LAN1_Backbone", [0.0, 3.0, house1_z + 4.0], [-1.5, 2.5, house1_z + 3.0], [0.4, 0.4, 0.4]),
        // MikroTik → eastGate
        ("east_wire", [-1.5, 2.5, house1_z + 3.0], [-4.0, 0.5, house1_z], [1.0, 0.6, 0.1]),
        // MikroTik → northGate
        ("north_wire", [-1.5, 2.5, house1_z + 3.0], [0.0, 1.5, house1_z + 2.0], [0.2, 0.8, 1.0]),
        // MikroTik → ironGate
        ("iron_wire", [-1.5, 2.5, house1_z + 3.0], [4.0, 0.5, house1_z - 1.0], [0.7, 0.7, 0.8]),
        // MikroTik → southGate
        ("south_wire", [-1.5, 2.5, house1_z + 3.0], [2.0, 0.0, house1_z - 2.0], [0.0, 0.9, 0.4]),
        // Router → JetStream (fiber path)
        ("fiber_to_jet", [0.0, 3.0, house1_z + 4.0], [0.0, 2.0, 0.0], [0.0, 0.5, 0.7]),
        // JetStream → swiftGate
        ("swift_wifi", [0.0, 2.0, 0.0], [0.0, 1.0, house2_z + 2.0], [0.9, 0.9, 0.2]),
        // JetStream → frameGate (WiFi)
        ("frame_wifi", [0.0, 2.0, 0.0], [-3.0, 0.0, house2_z], [0.8, 0.2, 0.8]),
        // Pixel roaming (dashed conceptually)
        ("pixel_roam", [1.5, 2.0, 0.0], [0.0, 1.0, house2_z + 2.0], [0.0, 1.0, 0.5]),
    ];

    for (name, from, to, color) in &connections {
        let wire = gen_wire(*from, *to, 0.05);
        let mut colored = wire;
        for n in colored.normals.iter_mut() {
            *n = [99.0, color[0] * 10.0, color[1] * 10.0];
        }
        println!("  {} → {}", name, name);
        world.push((colored, [0.0, 0.0, 0.0], 1.0));
    }

    // === ZONE PLANES (house footprints) ===
    println!("\n◆ GENERATING ZONE PLANES\n");

    // House 1 ground plane
    let h1_ground = gen_plane("House1_4422_Southgate", 14.0, 10.0);
    let mut h1_colored = h1_ground;
    for n in h1_colored.normals.iter_mut() { *n = [99.0, 2.0, 3.0]; }
    world.push((h1_colored, [0.0, -0.5, house1_z], 1.0));
    println!("  House 1: 4422 Southgate Ave (Brain Side)");

    // House 2 ground plane
    let h2_ground = gen_plane("House2_641_Samantha", 10.0, 8.0);
    let mut h2_colored = h2_ground;
    for n in h2_colored.normals.iter_mut() { *n = [99.0, 1.0, 2.0]; }
    world.push((h2_colored, [0.0, -0.5, house2_z], 1.0));
    println!("  House 2: 641 Samantha Ave (South Pole)");

    // WAN sky plane
    let wan_plane = gen_plane("WAN_Internet", 8.0, 4.0);
    let mut wan_colored = wan_plane;
    for n in wan_colored.normals.iter_mut() { *n = [99.0, 1.0, 3.0]; }
    world.push((wan_colored, [0.0, wan_y + 1.0, house1_z + 6.0], 1.0));
    println!("  WAN: 162.226.225.148/23");

    let count = world.len();
    println!("\n◆ TOTAL: {} objects in Mercator world", count);
    (world, count)
}

// === PROCEDURAL GEOMETRY GENERATORS ===

fn gen_sphere(name: &str, slices: u32, stacks: u32) -> MeshData {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();

    for i in 0..=stacks {
        let phi = std::f32::consts::PI * i as f32 / stacks as f32;
        for j in 0..=slices {
            let theta = 2.0 * std::f32::consts::PI * j as f32 / slices as f32;
            let x = phi.sin() * theta.cos();
            let y = phi.cos();
            let z = phi.sin() * theta.sin();
            positions.push([x, y, z]);
            normals.push([x, y, z]);
        }
    }
    for i in 0..stacks {
        for j in 0..slices {
            let a = i * (slices + 1) + j;
            let b = a + slices + 1;
            indices.push(a); indices.push(b); indices.push(a + 1);
            indices.push(a + 1); indices.push(b); indices.push(b + 1);
        }
    }
    MeshData { name: name.to_string(), positions, normals, indices }
}

fn gen_cube(name: &str) -> MeshData {
    let p: Vec<[f32;3]> = vec![
        [-1.0,-1.0,-1.0],[1.0,-1.0,-1.0],[1.0,1.0,-1.0],[-1.0,1.0,-1.0],
        [-1.0,-1.0,1.0],[1.0,-1.0,1.0],[1.0,1.0,1.0],[-1.0,1.0,1.0],
    ];
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    let faces: [(usize,usize,usize,usize,[f32;3]);6] = [
        (0,1,2,3,[0.0,0.0,-1.0]),(5,4,7,6,[0.0,0.0,1.0]),
        (4,0,3,7,[-1.0,0.0,0.0]),(1,5,6,2,[1.0,0.0,0.0]),
        (3,2,6,7,[0.0,1.0,0.0]),(4,5,1,0,[0.0,-1.0,0.0]),
    ];
    for (a,b,c,d,n) in &faces {
        let base = positions.len() as u32;
        positions.extend_from_slice(&[p[*a],p[*b],p[*c],p[*d]]);
        normals.extend_from_slice(&[*n,*n,*n,*n]);
        indices.extend_from_slice(&[base,base+1,base+2,base,base+2,base+3]);
    }
    MeshData { name: name.to_string(), positions, normals, indices }
}

fn gen_octahedron(name: &str) -> MeshData {
    let p = [[1.0,0.0,0.0],[-1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,-1.0,0.0],[0.0,0.0,1.0],[0.0,0.0,-1.0f32]];
    let tris: [[usize;3];8] = [[0,2,4],[2,1,4],[1,3,4],[3,0,4],[2,0,5],[1,2,5],[3,1,5],[0,3,5]];
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    for tri in &tris {
        let base = positions.len() as u32;
        let a = p[tri[0]]; let b = p[tri[1]]; let c = p[tri[2]];
        let n = cross([b[0]-a[0],b[1]-a[1],b[2]-a[2]], [c[0]-a[0],c[1]-a[1],c[2]-a[2]]);
        let l = (n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt().max(0.001);
        let nn = [n[0]/l, n[1]/l, n[2]/l];
        positions.extend_from_slice(&[a,b,c]);
        normals.extend_from_slice(&[nn,nn,nn]);
        indices.extend_from_slice(&[base,base+1,base+2]);
    }
    MeshData { name: name.to_string(), positions, normals, indices }
}

fn gen_diamond(name: &str) -> MeshData {
    // Elongated octahedron — taller Y
    let p = [[1.0,0.0,0.0],[-1.0,0.0,0.0],[0.0,1.5,0.0],[0.0,-1.5,0.0],[0.0,0.0,1.0],[0.0,0.0,-1.0f32]];
    let tris: [[usize;3];8] = [[0,2,4],[2,1,4],[1,3,4],[3,0,4],[2,0,5],[1,2,5],[3,1,5],[0,3,5]];
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    for tri in &tris {
        let base = positions.len() as u32;
        let a = p[tri[0]]; let b = p[tri[1]]; let c = p[tri[2]];
        let n = cross([b[0]-a[0],b[1]-a[1],b[2]-a[2]], [c[0]-a[0],c[1]-a[1],c[2]-a[2]]);
        let l = (n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt().max(0.001);
        let nn = [n[0]/l, n[1]/l, n[2]/l];
        positions.extend_from_slice(&[a,b,c]);
        normals.extend_from_slice(&[nn,nn,nn]);
        indices.extend_from_slice(&[base,base+1,base+2]);
    }
    MeshData { name: name.to_string(), positions, normals, indices }
}

fn gen_wire(from: [f32;3], to: [f32;3], thickness: f32) -> MeshData {
    // A thin rectangular prism connecting two points
    let dir = [to[0]-from[0], to[1]-from[1], to[2]-from[2]];
    let len = (dir[0]*dir[0]+dir[1]*dir[1]+dir[2]*dir[2]).sqrt();
    if len < 0.001 { return gen_cube("wire"); }

    // Find perpendicular vectors
    let d = [dir[0]/len, dir[1]/len, dir[2]/len];
    let up = if d[1].abs() < 0.9 { [0.0,1.0,0.0] } else { [1.0,0.0,0.0] };
    let right = cross(d, up);
    let rl = (right[0]*right[0]+right[1]*right[1]+right[2]*right[2]).sqrt().max(0.001);
    let r = [right[0]/rl*thickness, right[1]/rl*thickness, right[2]/rl*thickness];
    let u = cross(d, [r[0],r[1],r[2]]);
    let ul = (u[0]*u[0]+u[1]*u[1]+u[2]*u[2]).sqrt().max(0.001);
    let u = [u[0]/ul*thickness, u[1]/ul*thickness, u[2]/ul*thickness];

    let corners = [
        [from[0]-r[0]-u[0], from[1]-r[1]-u[1], from[2]-r[2]-u[2]],
        [from[0]+r[0]-u[0], from[1]+r[1]-u[1], from[2]+r[2]-u[2]],
        [from[0]+r[0]+u[0], from[1]+r[1]+u[1], from[2]+r[2]+u[2]],
        [from[0]-r[0]+u[0], from[1]-r[1]+u[1], from[2]-r[2]+u[2]],
        [to[0]-r[0]-u[0], to[1]-r[1]-u[1], to[2]-r[2]-u[2]],
        [to[0]+r[0]-u[0], to[1]+r[1]-u[1], to[2]+r[2]-u[2]],
        [to[0]+r[0]+u[0], to[1]+r[1]+u[1], to[2]+r[2]+u[2]],
        [to[0]-r[0]+u[0], to[1]-r[1]+u[1], to[2]-r[2]+u[2]],
    ];

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    let faces: [(usize,usize,usize,usize);6] = [
        (0,1,2,3),(5,4,7,6),(4,0,3,7),(1,5,6,2),(3,2,6,7),(4,5,1,0),
    ];
    for (a,b,c,dd) in &faces {
        let base = positions.len() as u32;
        let pa = corners[*a]; let pb = corners[*b]; let pc = corners[*c]; let pd = corners[*dd];
        let n = cross([pb[0]-pa[0],pb[1]-pa[1],pb[2]-pa[2]], [pc[0]-pa[0],pc[1]-pa[1],pc[2]-pa[2]]);
        let l = (n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt().max(0.001);
        let nn = [n[0]/l,n[1]/l,n[2]/l];
        positions.extend_from_slice(&[pa,pb,pc,pd]);
        normals.extend_from_slice(&[nn,nn,nn,nn]);
        indices.extend_from_slice(&[base,base+1,base+2,base,base+2,base+3]);
    }
    MeshData { name: "wire".to_string(), positions, normals, indices }
}

fn gen_plane(name: &str, width: f32, depth: f32) -> MeshData {
    let hw = width / 2.0;
    let hd = depth / 2.0;
    MeshData {
        name: name.to_string(),
        positions: vec![[-hw,0.0,-hd],[hw,0.0,-hd],[hw,0.0,hd],[-hw,0.0,hd]],
        normals: vec![[0.0,1.0,0.0];4],
        indices: vec![0,1,2,0,2,3],
    }
}

fn cross(a: [f32;3], b: [f32;3]) -> [f32;3] {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}

pub fn run_mercator() {
    let (world, count) = build_network_world();
    println!("\n◆ LAUNCHING MERCATOR RENDERER\n");

    let event_loop = winit::event_loop::EventLoop::new().expect("event loop");
    let title = format!("GAIA MERCATOR — Wave 245 — {} nodes · RTX 5090 · Vulkan", count);
    let mut app = render3d::App3D {
        gpu: None,
        window: None,
        meshes: world,
        title,
        frame_count: 0,
        start: std::time::Instant::now(),
    };
    event_loop.run_app(&mut app).expect("run");
}
