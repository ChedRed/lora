pub mod filer;
pub mod font;
pub mod lora;
pub mod print;
pub mod transform;

use std::io::Cursor;

use image::EncodableLayout;
use transform::Vector2;

use crate::content::{
    border::LoraBorderRef, collider::LoraColliderRef, object::LoraObjectRef, shape::LoraShapeRef,
    sound::LoraSoundRef, spawner::LoraSpawnerRef, text::LoraTextRef,
};

pub enum LoraToMainCommand {
    SetWindowTitle {
        text: String,
    },
    SetWindowSize {
        w: u32,
        h: u32,
    },
    SetWindowResizable {
        is: bool,
    },
    SetPhysicsGravity {
        x: f32,
        y: f32,
    },
    SetPhysicsHertz {
        hz: f64,
    },
    SetCameraPosition {
        x: f32,
        y: f32,
    },
    SetCameraScale {
        w: f32,
        h: f32,
    },
    GetWindowSize,
    GetKeyPressed {
        key: String,
    },
    GetCameraPosition,
    GetCameraScale,
    NewImage {
        image: String,
        scale: f32,
    },
    NewBorder {
        points: Vec<[f32; 2]>,
        indices: Option<Vec<[u32; 2]>>,
    },
    NewShape {
        kind: String,
        w: f32,
        h: f32,
        color: [f32; 4],
    },
    NewMesh {
        vertices: Vec<[f32; 8]>,
        indices: Vec<u32>,
    },
    NewCollider {
        shape: LoraShapeRef,
        collision: String,
    },
    NewSpawner {
        shape: Option<LoraShapeRef>,
        collider: Option<LoraColliderRef>,
    },
    NewSound {
        sound: String,
    },
    NewText {
        text: String,
        position: [f32; 2],
        bounds: Option<[i32; 4]>,
        size: f32,
        color: u32,
        wrap: Option<String>,
        align: Option<String>,
    },
    DrawPrimitive {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        color: [f32; 4],
        label: u32,
    },
    SpawnerSpawn {
        uuid: u128,
        x: f32,
        y: f32,
        r: f32,
    },
    BorderSetPosition {
        uuid: u128,
        x: f32,
        y: f32,
    },
    BorderSetAngle {
        uuid: u128,
        r: f32,
    },
    BorderPosition {
        uuid: u128,
    },
    BorderAngle {
        uuid: u128,
    },
    BorderEnable {
        uuid: u128,
    },
    BorderDisable {
        uuid: u128,
    },
    BorderToggle {
        uuid: u128,
    },
    ObjectSetWorld {
        parent_uuid: u128,
        uuid: u128,
        x: f32,
        y: f32,
        c: String,
    },
    ObjectSetPosition {
        parent_uuid: u128,
        uuid: u128,
        x: f32,
        y: f32,
        c: String,
    },
    ObjectSetMotion {
        parent_uuid: u128,
        uuid: u128,
        x: f32,
        y: f32,
        r: f32,
        c: String,
    },
    ObjectSetAngle {
        parent_uuid: u128,
        uuid: u128,
        r: f32,
    },
    ObjectGetWorld {
        parent_uuid: u128,
        uuid: u128,
    },
    ObjectGetPosition {
        parent_uuid: u128,
        uuid: u128,
    },
    ObjectGetMotion {
        parent_uuid: u128,
        uuid: u128,
    },
    ObjectAngle {
        parent_uuid: u128,
        uuid: u128,
    },
    ObjectImpulse {
        parent_uuid: u128,
        uuid: u128,
        x: f32,
        y: f32,
    },
    ObjectForce {
        parent_uuid: u128,
        uuid: u128,
        x: f32,
        y: f32,
    },
    ObjectShove {
        parent_uuid: u128,
        uuid: u128,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
    },
    ObjectTorque {
        parent_uuid: u128,
        uuid: u128,
        r: f32,
    },
    ObjectShow {
        parent_uuid: u128,
        uuid: u128,
    },
    ObjectHide {
        parent_uuid: u128,
        uuid: u128,
    },
    ObjectEnable {
        parent_uuid: u128,
        uuid: u128,
    },
    ObjectDisable {
        parent_uuid: u128,
        uuid: u128,
    },
    ObjectToggle {
        parent_uuid: u128,
        uuid: u128,
    },
    TextGetBounds {
        uuid: u128,
    },
    TextSetBounds {
        uuid: u128,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        c: String,
    },
    SoundPlay {
        uuid: u128,
    },
}

pub enum MainToLoraCommand {
    ReturnGetWindowSize { w: u32, h: u32 },
    ReturnKeyPressed { key: bool },
    ReturnCameraPosition { x: f32, y: f32 },
    ReturnCameraScale { w: f32, h: f32 },
    ReturnNewImage { image: LoraShapeRef },
    ReturnNewBorder { border: LoraBorderRef },
    ReturnNewShape { shape: LoraShapeRef },
    ReturnNewMesh { mesh: LoraShapeRef },
    ReturnNewCollider { collider: LoraColliderRef },
    ReturnNewSpawner { spawner: LoraSpawnerRef },
    ReturnNewObject { object: LoraObjectRef },
    ReturnNewSound { sound: LoraSoundRef },
    ReturnNewText { text: LoraTextRef },
    ReturnBorderGetPosition { position: [f32; 2] },
    ReturnBorderGetAngle { angle: f32 },
    ReturnObjectGetPosition { position: [f32; 2] },
    ReturnObjectGetWorld { position: [f32; 2] },
    ReturnObjectGetMotion { motion: [f32; 3] },
    ReturnObjectGetAngle { angle: f32 },
    ReturnTextGetBounds { bounds: [i32; 4] },
    Return,
}

pub enum MainToLoraCall {
    Load,
    Resized { x: f32, y: f32 },
    KeyPressed { code: String },
    KeyReleased { code: String },
    MousePressed { x: f32, y: f32, button: u32 },
    MouseReleased { x: f32, y: f32, button: u32 },
    MouseMoved { motion: (f32, f32) },
    MouseScrolled { motion: (f32, f32) },
    Collision { one: u128, two: u128 },
    Update { delta: f32 },
    Render,
    Exit,
}

pub enum LoraToMainCall {
    Load,
    Resized,
    KeyPressed,
    KeyReleased,
    MousePressed,
    MouseReleased,
    MouseMoved,
    MouseScrolled,
    Collision,
    Update,
    Render,
    GetWindowSize,
    Exit,
}

pub struct Xy {
    pub position: [f32; 2],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, serde::Deserialize, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 2],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

impl Vertex {
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 2]>() as wgpu::BufferAddress,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 4]>() as wgpu::BufferAddress,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32x4,
                },
            ],
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Location {
    pub position: [f32; 2],
    pub rotation: [f32; 2],
}

impl Location {
    pub fn new() -> Self {
        Self {
            position: [0., 0.],
            rotation: [0., 0.],
        }
    }
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Location>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 3,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 2]>() as wgpu::BufferAddress,
                    shader_location: 4,
                    format: wgpu::VertexFormat::Float32x2,
                },
            ],
        }
    }
}

#[derive(Clone, Copy)]
pub struct Displacement {
    pub position: Vector2,
    pub velocity: Vector2,
    pub rotation: f32,
}

impl Displacement {
    pub fn new() -> Self {
        Self {
            position: Vector2::new(),
            velocity: Vector2::new(),
            rotation: 0.,
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Primitive {
    pub xywh: [f32; 4],
    pub angle: f32,
    pub label: u32,
    pub _pad0: u32,
    pub _pad1: u32,
    pub color: [f32; 4],
}

impl Primitive {
    pub fn new() -> Self {
        Self {
            xywh: [0., 0., 0., 0.],
            angle: 0.,
            label: 0,
            _pad0: 0,
            _pad1: 0,
            color: [0., 0., 0., 0.],
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GPUPrimitives {
    pub count: u32,
    pub _pad: [u32; 3],
    pub scale: [f32; 2],
    pub position: [f32; 2],
    pub data: [Primitive; 256],
}

impl GPUPrimitives {
    pub fn from_vec(size: u32, data: &[Primitive]) -> Self {
        let mut primitives = GPUPrimitives {
            count: size,
            _pad: [0, 0, 0],
            scale: [0., 0.],
            position: [0., 0.],
            data: [Primitive {
                xywh: [0., 0., 0., 0.],
                angle: 0.,
                label: 0,
                _pad0: 0,
                _pad1: 0,
                color: [0., 0., 0., 0.],
            }; 256],
        };

        for (i, p) in data.iter().take(256).enumerate() {
            primitives.data[i] = *p;
        }

        primitives
    }
}

pub fn get_image(data: &Vec<u8>) -> (Vec<u8>, (u32, u32)) {
    let cursor = Cursor::new(data);
    let img = image::ImageReader::new(cursor)
        .with_guessed_format()
        .unwrap()
        .decode()
        .unwrap();
    let real_img = img.as_rgba8().unwrap();

    let dimensions = real_img.dimensions();
    let bytes = real_img.as_bytes();

    let mut real_bytes: Vec<u8> = Vec::new();
    for byte in bytes {
        real_bytes.push(*byte);
    }

    (real_bytes, dimensions)
}

#[cfg(target_arch = "wasm32")]
pub fn fatal(code: i32) -> ! {
    panic!("lora encountered a fatal error: {}", code);
}

#[cfg(not(target_arch = "wasm32"))]
pub fn fatal(code: i32) -> ! {
    std::process::exit(code);
}
