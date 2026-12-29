pub mod border;
pub mod collider;
pub mod object;
pub mod shape;
pub mod sound;
pub mod spawner;
pub mod text;

use chrono::TimeDelta;

use glyphon::TextArea;
use rapier2d::{prelude::*, utils::PoseOps};

use crossbeam::{
    channel::{Receiver, Sender, bounded},
    select,
};
use rapier2d::{
    dynamics::{
        CCDSolver, ImpulseJointSet, IntegrationParameters, IslandManager, MultibodyJointSet,
        RigidBodySet,
    },
    geometry::{BroadPhaseBvh, ColliderSet, CollisionEvent, ContactForceEvent, NarrowPhase},
    math::Vec2,
    pipeline::{ChannelEventCollector, PhysicsPipeline},
};
use rodio::{Decoder, MixerDeviceSink, Source};
use std::{io::Cursor, sync::mpsc, thread::JoinHandle};
use wgpu::{TextureFormat, naga::FastHashMap};

use winit::dpi::PhysicalSize;
use winit::event::{
    MouseButton,
    MouseScrollDelta::{self, LineDelta, PixelDelta},
};

use crate::{
    content::{
        border::{LoraBorder, LoraBorderRef},
        collider::{LoraCollider, LoraColliderRef},
        object::LoraObjectRef,
        shape::{LoraShape, LoraShapeRef},
        sound::{LoraSound, LoraSoundRef},
        spawner::{LoraSpawner, LoraSpawnerRef},
        text::{LoraText, LoraTextRef},
    },
    utils::{
        GPUPrimitives, Location, LoraToMainCall, LoraToMainCommand, MainToLoraCall,
        MainToLoraCommand, Primitive, Vertex, filer::Filer, font::FontGod, get_image, lora::Lora,
    },
};

pub struct Engine {
    filer: Filer,

    timestep: chrono::DateTime<chrono::Utc>,

    pub sampler: wgpu::Sampler,

    pub mouse: (f32, f32),
    pub keys: Vec<String>,

    pub lora_call: Sender<MainToLoraCall>,
    pub lora_back: Receiver<LoraToMainCall>,
    pub lora_cmd: Receiver<LoraToMainCommand>,
    pub lora_cmd_rev: Sender<LoraToMainCommand>,
    pub lora_rtrn: Sender<MainToLoraCommand>,
    pub lora_rtrn_rev: Receiver<MainToLoraCommand>,
    pub lora_handle: Option<JoinHandle<()>>,

    pub fontgod: FontGod,
    pub sink: MixerDeviceSink,
    pub primitives: Vec<Primitive>,

    pub lora_borders: FastHashMap<u128, LoraBorder>,
    pub lora_shapes: FastHashMap<u128, LoraShape>,
    pub lora_colliders: FastHashMap<u128, LoraCollider>,
    pub lora_spawners: FastHashMap<u128, LoraSpawner>,
    pub lora_sounds: FastHashMap<u128, LoraSound>,
    pub lora_texts: FastHashMap<u128, LoraText>,
    pub uuid: u128,

    pub gravity: Vec2,
    pub integration_parameters: IntegrationParameters,
    pub physics: PhysicsPipeline,
    pub island_manager: IslandManager,
    pub broad_phase: BroadPhaseBvh,
    pub narrow_phase: NarrowPhase,
    pub rigidbodies: RigidBodySet,
    pub colliders: ColliderSet,
    pub impulse_joints: ImpulseJointSet,
    pub multibody_joints: MultibodyJointSet,
    pub collision_recv: mpsc::Receiver<CollisionEvent>,
    pub _contact_recv: mpsc::Receiver<ContactForceEvent>,
    pub event_queue: ChannelEventCollector,
    pub ccd_solver: CCDSolver,
}

impl Engine {
    pub fn new(
        filer: Filer,
        verbose: bool,
        ctx: &mut crate::Parameters,
        format: TextureFormat,
    ) -> Self {
        let lua_code: String = filer.read_code();

        let sampler = ctx.device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });

        let mouse: (f32, f32) = (0., 0.);
        let keys: Vec<String> = Vec::new();

        let (main_cmd, lora_cmd) = bounded::<LoraToMainCommand>(1);
        let (lora_rtrn, main_rtrn) = bounded::<MainToLoraCommand>(1);
        let (lora_call, main_call) = bounded::<MainToLoraCall>(0);
        let (main_back, lora_back) = bounded::<LoraToMainCall>(0);

        let lora_cmd_rev = main_cmd.clone();
        let lora_rtrn_rev = main_rtrn.clone();

        let mut lora: Lora =
            Lora::new(lua_code, verbose, main_cmd, main_rtrn, main_call, main_back);
        let lora_handle = Some(
            std::thread::Builder::new()
                .name("lora".to_string())
                .spawn(move || {
                    lora.begin();
                })
                .unwrap(),
        );

        let fontgod: FontGod = FontGod::new(&ctx.device, &ctx.queue, format);
        let mut sink: MixerDeviceSink = rodio::DeviceSinkBuilder::open_default_sink().unwrap();
        sink.log_on_drop(false);
        let primitives: Vec<Primitive> = Vec::with_capacity(200);

        let lora_borders: FastHashMap<u128, LoraBorder> = FastHashMap::default();
        let lora_shapes: FastHashMap<u128, LoraShape> = FastHashMap::default();
        let lora_colliders: FastHashMap<u128, LoraCollider> = FastHashMap::default();
        let lora_spawners: FastHashMap<u128, LoraSpawner> = FastHashMap::default();
        let lora_sounds: FastHashMap<u128, LoraSound> = FastHashMap::default();
        let lora_texts: FastHashMap<u128, LoraText> = FastHashMap::default();
        let uuid: u128 = 0;

        let gravity = Vec2 { x: 0., y: 0. };
        let mut integration_parameters = IntegrationParameters::default();
        integration_parameters.dt = 1. / 100.;
        integration_parameters.length_unit = 100.;

        let physics = PhysicsPipeline::new();
        let island_manager = IslandManager::new();
        let broad_phase = BroadPhaseBvh::new();
        let narrow_phase = NarrowPhase::new();
        let rigidbodies = RigidBodySet::new();
        let colliders = ColliderSet::new();
        let impulse_joints = ImpulseJointSet::new();
        let multibody_joints = MultibodyJointSet::new();
        let (collision_send, collision_recv) = mpsc::channel::<CollisionEvent>();
        let (contact_send, contact_recv) = mpsc::channel::<ContactForceEvent>();
        let event_queue = ChannelEventCollector::new(collision_send, contact_send);
        let ccd_solver = CCDSolver::new();

        let mut engine = Engine {
            filer,

            timestep: chrono::Utc::now(),

            sampler,

            mouse,
            keys,

            lora_call,
            lora_back,
            lora_cmd,
            lora_cmd_rev,
            lora_rtrn,
            lora_rtrn_rev,
            lora_handle,

            fontgod,
            sink,
            primitives,

            lora_borders,
            lora_shapes,
            lora_colliders,
            lora_spawners,
            lora_sounds,
            lora_texts,
            uuid,

            gravity,
            integration_parameters,
            physics,
            island_manager,
            broad_phase,
            narrow_phase,
            rigidbodies,
            colliders,
            impulse_joints,
            multibody_joints,
            collision_recv,
            _contact_recv: contact_recv,
            event_queue,
            ccd_solver,
        };

        engine
            .lora_call
            .send(MainToLoraCall::Load)
            .expect("Calling Load tx command failed!");
        engine.handle_lora_loop(ctx);

        engine
    }

    pub fn window_resized(&mut self, size: PhysicalSize<u32>, ctx: &mut crate::Parameters) {
        self.lora_call
            .send(MainToLoraCall::Resized {
                x: size.width as f32,
                y: size.height as f32,
            })
            .expect("Calling Resized tx command failed!");
        self.handle_lora_loop(ctx);
    }

    pub fn keyboard_inputs(&mut self, state: bool, key: String, ctx: &mut crate::Parameters) {
        if state {
            self.keys.push(key.clone());
            self.lora_call
                .send(MainToLoraCall::KeyPressed { code: key })
                .expect("Calling KeyPressed tx command failed!");
        } else {
            self.keys.retain(|k| k != &key);
            self.lora_call
                .send(MainToLoraCall::KeyReleased { code: key })
                .expect("Calling KeyReleased tx command failed!");
        }
        self.handle_lora_loop(ctx);
    }

    pub fn mouse_button_inputs(
        &mut self,
        button: MouseButton,
        state: bool,
        ctx: &mut crate::Parameters,
    ) {
        let numerical_button: u32;
        match button {
            MouseButton::Left => {
                numerical_button = 1;
            }
            MouseButton::Right => {
                numerical_button = 2;
            }
            MouseButton::Middle => {
                numerical_button = 3;
            }
            MouseButton::Back => {
                numerical_button = 4;
            }
            MouseButton::Forward => {
                numerical_button = 5;
            }
            MouseButton::Other(num) => {
                numerical_button = (6 + num) as u32;
            }
        }
        if state {
            self.lora_call
                .send(MainToLoraCall::MousePressed {
                    x: self.mouse.0,
                    y: self.mouse.1,
                    button: numerical_button,
                })
                .expect("Calling MousePressed tx command failed!");
        } else {
            self.lora_call
                .send(MainToLoraCall::MouseReleased {
                    x: self.mouse.0,
                    y: self.mouse.1,
                    button: numerical_button,
                })
                .expect("Calling MouseReleased tx command failed!");
        }
        self.handle_lora_loop(ctx);
    }

    pub fn mouse_movement_inputs(&mut self, motion: (f64, f64), ctx: &mut crate::Parameters) {
        let simple_motion: (f32, f32) = (motion.0 as f32, motion.1 as f32);
        self.lora_call
            .send(MainToLoraCall::MouseMoved {
                motion: simple_motion,
            })
            .expect("Calling MouseMoved tx command failed!");
        self.handle_lora_loop(ctx);
    }

    pub fn mouse_scroll_inputs(&mut self, delta: MouseScrollDelta, ctx: &mut crate::Parameters) {
        let simple_motion: (f32, f32);
        match delta {
            PixelDelta(position) => {
                simple_motion = (position.x as f32, position.y as f32);
            }
            LineDelta(x, y) => {
                simple_motion = (x, y);
            }
        }
        self.lora_call
            .send(MainToLoraCall::MouseScrolled {
                motion: simple_motion,
            })
            .expect("Calling MouseScrolled tx command failed!");
        self.handle_lora_loop(ctx);
    }

    pub fn object_render(
        &mut self,
        renderpass: &mut wgpu::RenderPass,
        current_time: chrono::DateTime<chrono::Utc>,
        ctx: &mut crate::Parameters,
    ) {
        while self.timestep < current_time {
            self.lora_call
                .send(MainToLoraCall::Update {
                    delta: self.integration_parameters.dt,
                })
                .expect("Calling Update tx command failed!");
            self.handle_lora_loop(ctx);

            self.physics.step(
                self.gravity,
                &self.integration_parameters,
                &mut self.island_manager,
                &mut self.broad_phase,
                &mut self.narrow_phase,
                &mut self.rigidbodies,
                &mut self.colliders,
                &mut self.impulse_joints,
                &mut self.multibody_joints,
                &mut self.ccd_solver,
                &(),
                &mut self.event_queue,
            );

            while let Ok(event) = self.collision_recv.try_recv() {
                match event {
                    CollisionEvent::Started(collider1, collider2, _flags) => {
                        let one = self
                            .rigidbodies
                            .get(self.colliders.get(collider1).unwrap().parent().unwrap())
                            .unwrap()
                            .user_data;
                        let two = self
                            .rigidbodies
                            .get(self.colliders.get(collider2).unwrap().parent().unwrap())
                            .unwrap()
                            .user_data;
                        self.lora_call
                            .send(MainToLoraCall::Collision { one, two })
                            .expect("Calling Collision tx command failed!");
                        self.handle_lora_loop(ctx);
                    }
                    CollisionEvent::Stopped(_collider1, _collider2, _flags) => {}
                }
            }

            self.timestep += ctx.delta;
        }

        for obj in self.lora_spawners.iter_mut() {
            if !obj.1.renderable() {
                continue;
            }
            let real_vertex_buffer = &obj.1.vertex_buffer.as_mut().unwrap();
            let real_location_buffer = &obj.1.location_buffer.as_mut().unwrap();
            let real_index_buffer = &obj.1.index_buffer.as_mut().unwrap();
            for item in obj.1.rigidhandles.iter() {
                let body = self.rigidbodies.get_mut(*item.1).unwrap();
                let loc = obj.1.locations.get_mut(item.0).unwrap();
                let pose = body.position();
                let pos = pose.translation;
                let rot: f32 = pose.rotation.angle();
                loc.position = [pos.x, pos.y];
                loc.rotation = [rot, 0.];
                body.reset_forces(true);
                body.reset_torques(true);
            }

            let locations: Vec<Location> = obj.1.locations.values().copied().collect();
            ctx.queue
                .write_buffer(&real_location_buffer, 0, bytemuck::cast_slice(&locations));
            renderpass.set_vertex_buffer(0, real_vertex_buffer.slice(..));
            renderpass.set_vertex_buffer(1, real_location_buffer.slice(..));

            if let Some(bindgroup) = &obj.1.texture_bind_group {
                renderpass.set_bind_group(1, bindgroup, &[]);
            }
            renderpass.set_index_buffer(real_index_buffer.slice(..), wgpu::IndexFormat::Uint32);
            renderpass.draw_indexed(0..obj.1.indices as u32, 0, 0..obj.1.locations.len() as _);
        }
    }

    pub fn primitive_prerender(
        &mut self,
        primitive_buffer: &wgpu::Buffer,
        ctx: &mut crate::Parameters,
    ) {
        self.lora_call
            .send(MainToLoraCall::Render)
            .expect("Calling Render tx command failed!");
        self.handle_lora_loop(ctx);

        let mut primitive_box: GPUPrimitives =
            GPUPrimitives::from_vec(self.primitives.len() as u32, &self.primitives);
        primitive_box.scale = [ctx.gpu_view.scale[0], ctx.gpu_view.scale[1]];
        primitive_box.position = [ctx.gpu_view.position[0], ctx.gpu_view.position[1]];
        self.primitives.clear();

        ctx.queue
            .write_buffer(primitive_buffer, 0, &bytemuck::bytes_of(&[primitive_box]));
    }

    pub fn font_render(
        &mut self,
        renderpass: &mut wgpu::RenderPass,
        scale: f32,
        ctx: &mut crate::Parameters,
    ) {
        let mut finalitems: Vec<TextArea> = Vec::new();
        for item in self.lora_texts.iter_mut() {
            item.1
                .buffer
                .set_size(Some(ctx.size.width as f32), Some(ctx.size.height as f32));
            finalitems.push(TextArea {
                buffer: &item.1.buffer,
                left: item.1.position[0],
                top: item.1.position[1],
                scale,
                bounds: item.1.bounds,
                default_color: item.1.color,
                custom_glyphs: &[],
            });
        }

        self.fontgod.render(renderpass, finalitems, ctx);
    }

    pub fn exit(&mut self, ctx: &mut crate::Parameters) {
        self.lora_call
            .send(MainToLoraCall::Exit)
            .expect("Calling Exit tx command failed!");
        self.handle_lora_loop(ctx);
        if let Some(join_handle) = self.lora_handle.take() {
            join_handle.join().expect("Joining lora_handle failed!");
        };
    }

    fn handle_lora_commands(&mut self, v: LoraToMainCommand, ctx: &mut crate::Parameters) {
        match v {
            LoraToMainCommand::SetWindowTitle { text } => {
                ctx.window.set_title(text.as_str());
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for SetWindowTitle failed!");
            }
            LoraToMainCommand::SetWindowSize { w, h } => {
                _ = ctx.window.request_inner_size(PhysicalSize {
                    width: w,
                    height: h,
                }); // null setting is permitted here
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for PhysicalSize failed!");
            }
            LoraToMainCommand::SetWindowResizable { is } => {
                ctx.window.set_resizable(is);
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for SetWindowResizable failed!");
            }
            LoraToMainCommand::SetPhysicsGravity { x, y } => {
                self.gravity = Vec2 { x, y };
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for SetPhysicsGravity failed!");
            }
            LoraToMainCommand::SetPhysicsHertz { hz } => {
                let pre_delta: f64 = 1f64 / hz;
                ctx.delta = TimeDelta::seconds(pre_delta.trunc() as i64)
                    + TimeDelta::nanoseconds((pre_delta.fract() * 1_000_000_000.0) as i64);
                self.integration_parameters.dt = pre_delta as f32;
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for SetPhysicsHertz failed!");
            }
            LoraToMainCommand::SetCameraPosition { x, y } => {
                ctx.view.position = (x, y);
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for SetCameraPosition failed!");
            }
            LoraToMainCommand::SetCameraScale { w, h } => {
                ctx.view.scale = (w, h);
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for SetCameraScale failed!");
            }
            LoraToMainCommand::GetWindowSize => {
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnGetWindowSize {
                        w: ctx.size.width,
                        h: ctx.size.height,
                    })
                    .expect("Sending ReturnGetWindowSize tx command failed!");
            }
            LoraToMainCommand::GetKeyPressed { key } => {
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnKeyPressed {
                        key: self.keys.contains(&key),
                    })
                    .expect("Sending ReturnKeyPressed tx command failed!");
            }
            LoraToMainCommand::GetCameraPosition => {
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnCameraPosition {
                        x: ctx.view.position.0,
                        y: ctx.view.position.1,
                    })
                    .expect("Sending ReturnCameraPosition tx command failed!");
            }
            LoraToMainCommand::GetCameraScale => {
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnCameraScale {
                        w: ctx.view.scale.0,
                        h: ctx.view.scale.1,
                    })
                    .expect("Sending ReturnCameraScale tx command failed!");
            }
            LoraToMainCommand::NewBorder { points, indices } => {
                let mut vertices: Vec<Vec2> = Vec::new();
                for point in points {
                    vertices.push(Vec2 {
                        x: point[0],
                        y: point[1],
                    });
                }

                self.lora_borders.insert(
                    self.uuid,
                    LoraBorder::new(
                        self.uuid,
                        vertices,
                        indices,
                        &mut self.rigidbodies,
                        &mut self.colliders,
                    ),
                );
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnNewBorder {
                        border: LoraBorderRef {
                            uuid: self.uuid,
                            tx: self.lora_cmd_rev.clone(),
                            rx: self.lora_rtrn_rev.clone(),
                        },
                    })
                    .expect("Sending ReturnNewBorder tx command failed!");
                self.uuid += 1;
            }
            LoraToMainCommand::NewImage { image, scale } => {
                let mut vertices: Vec<Vertex> = Vec::new();
                let mut indices: Vec<u32> = Vec::new();

                let new_scale = scale;
                let (image_bytes, image_scale) = get_image(self.filer.read_file(image).unwrap());
                vertices.push(Vertex {
                    position: [0., 0.],
                    uv: [0., 0.],
                    color: [1., 1., 1., 1.],
                });
                vertices.push(Vertex {
                    position: [image_scale.0 as f32 * new_scale, 0.],
                    uv: [1., 0.],
                    color: [1., 1., 1., 1.],
                });
                vertices.push(Vertex {
                    position: [0., image_scale.1 as f32 * new_scale],
                    uv: [0., 1.],
                    color: [1., 1., 1., 1.],
                });
                vertices.push(Vertex {
                    position: [
                        image_scale.0 as f32 * new_scale,
                        image_scale.1 as f32 * new_scale,
                    ],
                    uv: [1., 1.],
                    color: [1., 1., 1., 1.],
                });

                indices.push(0);
                indices.push(1);
                indices.push(2);
                indices.push(3);

                self.lora_shapes.insert(
                    self.uuid,
                    LoraShape::new(vertices, indices, Some(image_bytes), Some(image_scale)),
                );
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnNewImage {
                        image: LoraShapeRef {
                            uuid: self.uuid,
                            tx: self.lora_cmd_rev.clone(),
                        },
                    })
                    .expect("Sending ReturnNewImage tx command failed!");
                self.uuid += 1;
            }
            LoraToMainCommand::NewShape { kind, w, h, color } => {
                let mut vertices: Vec<Vertex> = Vec::new();
                let mut indices: Vec<u32> = Vec::new();
                if kind == "rectangle" {
                    vertices.push(Vertex {
                        position: [0., 0.],
                        uv: [0., 0.],
                        color,
                    });
                    vertices.push(Vertex {
                        position: [w, 0.],
                        uv: [1., 0.],
                        color,
                    });
                    vertices.push(Vertex {
                        position: [0., h],
                        uv: [0., 1.],
                        color,
                    });
                    vertices.push(Vertex {
                        position: [w, h],
                        uv: [1., 1.],
                        color,
                    });

                    indices.push(0);
                    indices.push(1);
                    indices.push(2);
                    indices.push(3);
                } else if kind == "triangle" {
                    vertices.push(Vertex {
                        position: [0., 0.],
                        uv: [0., 0.],
                        color,
                    });
                    vertices.push(Vertex {
                        position: [w, 0.],
                        uv: [1., 0.],
                        color,
                    });
                    vertices.push(Vertex {
                        position: [0., h],
                        uv: [0., 1.],
                        color,
                    });

                    indices.push(0);
                    indices.push(1);
                    indices.push(2);
                }
                self.lora_shapes
                    .insert(self.uuid, LoraShape::new(vertices, indices, None, None));
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnNewShape {
                        shape: LoraShapeRef {
                            uuid: self.uuid,
                            tx: self.lora_cmd_rev.clone(),
                        },
                    })
                    .expect("Sending ReturnNewShape tx command failed!");
                self.uuid += 1;
            }
            LoraToMainCommand::NewMesh { vertices, indices } => {
                let mut new_vertices: Vec<Vertex> = Vec::new();
                for vertex in vertices {
                    new_vertices.push(Vertex {
                        position: [vertex[0], vertex[1]],
                        uv: [vertex[2], vertex[3]],
                        color: [vertex[4], vertex[5], vertex[6], vertex[7]],
                    });
                }

                self.lora_shapes
                    .insert(self.uuid, LoraShape::new(new_vertices, indices, None, None));
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnNewMesh {
                        mesh: LoraShapeRef {
                            uuid: self.uuid,
                            tx: self.lora_cmd_rev.clone(),
                        },
                    })
                    .expect("Sending ReturnNewMesh tx command failed!");
                self.uuid += 1;
            }
            LoraToMainCommand::NewCollider { shape, collision } => {
                let real_shape: &LoraShape = self.lora_shapes.get(&shape.uuid).unwrap();
                let vertices: Vec<Vertex> = real_shape.vertices.clone();
                let indices: Vec<u32> = real_shape.indices.clone();

                self.lora_colliders
                    .insert(self.uuid, LoraCollider::new(vertices, indices, collision));
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnNewCollider {
                        collider: LoraColliderRef {
                            uuid: self.uuid,
                            tx: self.lora_cmd_rev.clone(),
                        },
                    })
                    .expect("Sending ReturnNewCollider tx command failed!");
                self.uuid += 1;
            }
            LoraToMainCommand::NewSpawner { shape, collider } => {
                let mut final_shape: Option<LoraShape> = None;
                let mut final_collider: Option<LoraCollider> = None;

                if let Some(real_shape) = shape {
                    final_shape = self.lora_shapes.get(&real_shape.uuid).cloned();
                }
                if let Some(real_collider) = collider {
                    final_collider = self.lora_colliders.get(&real_collider.uuid).cloned();
                }

                self.lora_spawners.insert(
                    self.uuid,
                    LoraSpawner::new(
                        &ctx.device,
                        &ctx.queue,
                        &self.sampler,
                        &ctx.texture_bind_layout,
                        final_shape,
                        final_collider,
                    ),
                );
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnNewSpawner {
                        spawner: LoraSpawnerRef {
                            uuid: self.uuid,
                            tx: self.lora_cmd_rev.clone(),
                            rx: self.lora_rtrn_rev.clone(),
                        },
                    })
                    .expect("Sending ReturnNewSpawner tx command failed!");
                self.uuid += 1;
            }
            LoraToMainCommand::NewSound { sound } => {
                let sound = self.filer.read_file(sound).unwrap();
                let sound_cursor = Cursor::new(sound.clone().into_boxed_slice());
                let source = Decoder::try_from(sound_cursor).unwrap().buffered();

                self.lora_sounds.insert(self.uuid, LoraSound::new(source));
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnNewSound {
                        sound: LoraSoundRef {
                            uuid: self.uuid,
                            tx: self.lora_cmd_rev.clone(),
                            rx: self.lora_rtrn_rev.clone(),
                        },
                    })
                    .expect("Sending ReturnNewSound tx command failed!");
                self.uuid += 1;
            }
            LoraToMainCommand::NewText {
                text,
                position,
                bounds,
                size,
                color,
                wrap,
                align,
            } => {
                let mut numwrap: u8 = 0;

                if let Some(real_wrap) = wrap {
                    match real_wrap.as_str() {
                        "word" => numwrap = 1,
                        "char" => numwrap = 2,
                        "both" => numwrap = 3,
                        _ => numwrap = 0, // also warn as unexpected
                    }
                }

                let mut numalign: u8 = 0;

                if let Some(real_align) = align {
                    match real_align.as_str() {
                        "left" => numalign = 0,
                        "center" => numalign = 1,
                        "right" => numalign = 2,
                        "justified" => numalign = 3,
                        "end" => numalign = 4,
                        _ => numalign = 0, // also warn as unexpected
                    }
                }

                self.lora_texts.insert(
                    self.uuid,
                    LoraText::new(
                        &mut self.fontgod,
                        text,
                        size,
                        color,
                        position,
                        bounds,
                        numwrap,
                        numalign,
                    ),
                );
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnNewText {
                        text: LoraTextRef {
                            uuid: self.uuid,
                            tx: self.lora_cmd_rev.clone(),
                            rx: self.lora_rtrn_rev.clone(),
                        },
                    })
                    .expect("Sending ReturnNewText tx command failed!");
                self.uuid += 1;
            }
            LoraToMainCommand::DrawPrimitive {
                x,
                y,
                w,
                h,
                r,
                color,
                label,
            } => {
                self.primitives.push(Primitive {
                    xywh: [x, y, w, h],
                    angle: r,
                    label,
                    _pad0: 0,
                    _pad1: 0,
                    color,
                });
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for DrawPrimitive failed!");
            }
            LoraToMainCommand::SpawnerSpawn { uuid, x, y, r } => {
                let spawner: &mut LoraSpawner = self.lora_spawners.get_mut(&uuid).unwrap();
                let center = spawner.center.unwrap();

                spawner.spawn(
                    self.uuid,
                    x - center.0,
                    y - center.1,
                    r.to_radians(),
                    &mut self.rigidbodies,
                    &mut self.colliders,
                );
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnNewObject {
                        object: LoraObjectRef {
                            parent_uuid: uuid,
                            uuid: self.uuid,
                            tx: self.lora_cmd_rev.clone(),
                            rx: self.lora_rtrn_rev.clone(),
                        },
                    })
                    .expect("Sending ReturnReturnNewObject tx command failed!");
                self.uuid += 1;
            }
            LoraToMainCommand::BorderSetPosition { uuid, x, y } => {
                let border: &mut LoraBorder = self.lora_borders.get_mut(&uuid).unwrap();
                let body = self.rigidbodies.get_mut(border.rigidhandle).unwrap();
                body.set_next_kinematic_translation(Vec2 { x, y });
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for BorderSetPosition failed!");
            }
            LoraToMainCommand::BorderSetAngle { uuid, r } => {
                let border: &mut LoraBorder = self.lora_borders.get_mut(&uuid).unwrap();
                let body = self.rigidbodies.get_mut(border.rigidhandle).unwrap();
                body.set_next_kinematic_rotation(Rot2 {
                    re: r.to_radians().cos(),
                    im: r.to_radians().sin(),
                });
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for BorderSetAngle failed!");
            }
            LoraToMainCommand::BorderPosition { uuid } => {
                let border: &mut LoraBorder = self.lora_borders.get_mut(&uuid).unwrap();
                let body = self.rigidbodies.get_mut(border.rigidhandle).unwrap();
                let preposition = body.next_position().translation();
                let position: [f32; 2] = [preposition.x, preposition.y];
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnBorderGetPosition { position })
                    .expect("Sending ReturnBorderGetPosition tx command failed!");
            }
            LoraToMainCommand::BorderAngle { uuid } => {
                let border: &mut LoraBorder = self.lora_borders.get_mut(&uuid).unwrap();
                let body = self.rigidbodies.get_mut(border.rigidhandle).unwrap();
                let angle = body.next_position().rotation().angle();
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnBorderGetAngle { angle })
                    .expect("Sending ReturnBorderGetAngle tx command failed!");
            }
            LoraToMainCommand::BorderEnable { uuid } => {
                let border: &mut LoraBorder = self.lora_borders.get_mut(&uuid).unwrap();
                let body = self.rigidbodies.get_mut(border.rigidhandle).unwrap();
                body.set_enabled(true);
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for BorderEnable failed!");
            }
            LoraToMainCommand::BorderDisable { uuid } => {
                let border: &mut LoraBorder = self.lora_borders.get_mut(&uuid).unwrap();
                let body = self.rigidbodies.get_mut(border.rigidhandle).unwrap();
                body.set_enabled(false);
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for BorderDisable failed!");
            }
            LoraToMainCommand::BorderToggle { uuid } => {
                let border: &mut LoraBorder = self.lora_borders.get_mut(&uuid).unwrap();
                let body = self.rigidbodies.get_mut(border.rigidhandle).unwrap();
                body.set_enabled(!body.is_enabled());
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for BorderToggle failed!");
            }
            LoraToMainCommand::ObjectSetWorld {
                parent_uuid,
                uuid,
                x,
                y,
                c,
            } => {
                let spawner: &LoraSpawner = self.lora_spawners.get(&parent_uuid).unwrap();
                let object: &RigidBodyHandle = spawner.rigidhandles.get(&uuid).unwrap();

                if let Some(body) = self.rigidbodies.get_mut(*object) {
                    let oldpos = body.translation();

                    let mut n_x = x;
                    let mut n_y = y;

                    if !c.contains("x") {
                        n_x = oldpos.x;
                    }
                    if !c.contains("y") {
                        n_y = oldpos.y;
                    }

                    body.set_translation(Vector2 { x: n_x, y: n_y }, true);
                }
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for ObjectSetWorld failed!");
            }
            LoraToMainCommand::ObjectSetPosition {
                parent_uuid,
                uuid,
                x,
                y,
                c,
            } => {
                let spawner: &LoraSpawner = self.lora_spawners.get(&parent_uuid).unwrap();
                let object: &RigidBodyHandle = spawner.rigidhandles.get(&uuid).unwrap();
                if let Some(body) = self.rigidbodies.get_mut(*object) {
                    let pre_position = body.center_of_mass();
                    let pre_translation = body.translation();

                    let mut n_x = x;
                    let mut n_y = y;

                    if !c.contains("x") {
                        n_x = body.center_of_mass().x;
                    }
                    if !c.contains("y") {
                        n_y = body.center_of_mass().y;
                    }

                    body.set_translation(
                        Vector2 {
                            x: n_x - pre_position.x + pre_translation.x,
                            y: n_y - pre_position.y + pre_translation.y,
                        },
                        true,
                    );
                }
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for ObjectSetPosition failed!");
            }
            LoraToMainCommand::ObjectSetMotion {
                parent_uuid,
                uuid,
                x,
                y,
                r,
                c,
            } => {
                let spawner: &LoraSpawner = self.lora_spawners.get(&parent_uuid).unwrap();
                let object: &RigidBodyHandle = spawner.rigidhandles.get(&uuid).unwrap();
                if let Some(body) = self.rigidbodies.get_mut(*object) {
                    let mut n_x = x;
                    let mut n_y = y;
                    let mut n_r = r;

                    if !c.contains("x") {
                        n_x = body.linvel().x;
                    }
                    if !c.contains("y") {
                        n_y = body.linvel().y;
                    }
                    if !c.contains("r") {
                        n_r = body.angvel();
                    }

                    body.set_linvel(Vector2 { x: n_x, y: n_y }, true);
                    body.set_angvel(n_r, true);
                }
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for ObjectSetMotion failed!");
            }
            LoraToMainCommand::ObjectSetAngle {
                parent_uuid,
                uuid,
                r,
            } => {
                let spawner: &LoraSpawner = self.lora_spawners.get(&parent_uuid).unwrap();
                let object: &RigidBodyHandle = spawner.rigidhandles.get(&uuid).unwrap();
                if let Some(body) = self.rigidbodies.get_mut(*object) {
                    body.set_rotation(
                        Rot2 {
                            re: r.to_radians().cos(),
                            im: r.to_radians().sin(),
                        },
                        true,
                    );
                }
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for ObjectSetAngle failed!");
            }
            LoraToMainCommand::ObjectGetWorld { parent_uuid, uuid } => {
                let mut position: [f32; 2] = [0., 0.];
                let spawner: &LoraSpawner = self.lora_spawners.get(&parent_uuid).unwrap();
                let object: &RigidBodyHandle = spawner.rigidhandles.get(&uuid).unwrap();
                if let Some(body) = self.rigidbodies.get_mut(*object) {
                    let pre_position = body.translation();
                    position[0] = pre_position.x;
                    position[1] = pre_position.y;
                }
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnObjectGetWorld { position })
                    .expect("Sending ReturnObjectGetWorld tx command failed!");
            }
            LoraToMainCommand::ObjectGetPosition { parent_uuid, uuid } => {
                let mut position: [f32; 2] = [0., 0.];
                let spawner: &LoraSpawner = self.lora_spawners.get(&parent_uuid).unwrap();
                let object: &RigidBodyHandle = spawner.rigidhandles.get(&uuid).unwrap();
                if let Some(body) = self.rigidbodies.get_mut(*object) {
                    let pre_position = body.center_of_mass();
                    position[0] = pre_position.x;
                    position[1] = pre_position.y;
                }
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnObjectGetPosition { position })
                    .expect("Sending ReturnObjectGetPosition tx command failed!");
            }
            LoraToMainCommand::ObjectGetMotion { parent_uuid, uuid } => {
                let mut motion: [f32; 3] = [0., 0., 0.];
                let spawner: &LoraSpawner = self.lora_spawners.get(&parent_uuid).unwrap();
                let object: &RigidBodyHandle = spawner.rigidhandles.get(&uuid).unwrap();
                if let Some(body) = self.rigidbodies.get_mut(*object) {
                    let pre_motion = body.linvel();
                    let pre_motionang = body.angvel();
                    motion[0] = pre_motion.x;
                    motion[1] = pre_motion.y;
                    motion[2] = pre_motionang;
                }
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnObjectGetMotion { motion })
                    .expect("Sending ReturnObjectGetMotion tx command failed!");
            }
            LoraToMainCommand::ObjectAngle { parent_uuid, uuid } => {
                let mut angle: f32 = 0.;
                let spawner: &LoraSpawner = self.lora_spawners.get(&parent_uuid).unwrap();
                let object: &RigidBodyHandle = spawner.rigidhandles.get(&uuid).unwrap();
                if let Some(body) = self.rigidbodies.get_mut(*object) {
                    angle = body.rotation().angle().to_degrees();
                }
                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnObjectGetAngle { angle })
                    .expect("Sending ReturnObjectGetAngle tx command failed!");
            }
            LoraToMainCommand::ObjectImpulse {
                parent_uuid,
                uuid,
                x,
                y,
            } => {
                let spawner: &LoraSpawner = self.lora_spawners.get(&parent_uuid).unwrap();
                let object: &RigidBodyHandle = spawner.rigidhandles.get(&uuid).unwrap();
                if let Some(body) = self.rigidbodies.get_mut(*object) {
                    body.apply_impulse(Vector2 { x, y }, true);
                }
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for ObjectImpulse failed!");
            }
            LoraToMainCommand::ObjectForce {
                parent_uuid,
                uuid,
                x,
                y,
            } => {
                let spawner: &LoraSpawner = self.lora_spawners.get(&parent_uuid).unwrap();
                let object: &RigidBodyHandle = spawner.rigidhandles.get(&uuid).unwrap();
                if let Some(body) = self.rigidbodies.get_mut(*object) {
                    body.add_force(Vector2 { x, y }, true);
                }
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for ObjectForce failed!");
            }
            LoraToMainCommand::ObjectShove {
                parent_uuid,
                uuid,
                x1,
                y1,
                x2,
                y2,
            } => {
                let spawner: &LoraSpawner = self.lora_spawners.get(&parent_uuid).unwrap();
                let object: &RigidBodyHandle = spawner.rigidhandles.get(&uuid).unwrap();
                if let Some(body) = self.rigidbodies.get_mut(*object) {
                    body.add_force_at_point(
                        Vector2 { x: x1, y: y1 },
                        Vector2 { x: x2, y: y2 },
                        true,
                    );
                }
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for ObjectShove failed!");
            }
            LoraToMainCommand::ObjectTorque {
                parent_uuid,
                uuid,
                r,
            } => {
                let spawner: &LoraSpawner = self.lora_spawners.get(&parent_uuid).unwrap();
                let object: &RigidBodyHandle = spawner.rigidhandles.get(&uuid).unwrap();
                if let Some(body) = self.rigidbodies.get_mut(*object) {
                    body.add_torque(r, true);
                }
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for ObjectTorque failed!");
            }
            LoraToMainCommand::ObjectShow { parent_uuid, uuid } => {
                let spawner: &mut LoraSpawner = self.lora_spawners.get_mut(&parent_uuid).unwrap();
                let status: &mut bool = spawner.status.get_mut(&uuid).unwrap();
                *status = true;
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for ObjectShow failed!");
            }
            LoraToMainCommand::ObjectHide { parent_uuid, uuid } => {
                let spawner: &mut LoraSpawner = self.lora_spawners.get_mut(&parent_uuid).unwrap();
                let status: &mut bool = spawner.status.get_mut(&uuid).unwrap();
                *status = false;
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for ObjectHide failed!");
            }
            LoraToMainCommand::ObjectEnable { parent_uuid, uuid } => {
                let spawner: &LoraSpawner = self.lora_spawners.get(&parent_uuid).unwrap();
                let object: &RigidBodyHandle = spawner.rigidhandles.get(&uuid).unwrap();
                if let Some(body) = self.rigidbodies.get_mut(*object) {
                    body.set_enabled(true);
                }
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for ObjectEnable failed!");
            }
            LoraToMainCommand::ObjectDisable { parent_uuid, uuid } => {
                let spawner: &LoraSpawner = self.lora_spawners.get(&parent_uuid).unwrap();
                let object: &RigidBodyHandle = spawner.rigidhandles.get(&uuid).unwrap();
                if let Some(body) = self.rigidbodies.get_mut(*object) {
                    body.set_enabled(false);
                }
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for ObjectDisable failed!");
            }
            LoraToMainCommand::ObjectToggle { parent_uuid, uuid } => {
                let spawner: &LoraSpawner = self.lora_spawners.get(&parent_uuid).unwrap();
                let object: &RigidBodyHandle = spawner.rigidhandles.get(&uuid).unwrap();
                if let Some(body) = self.rigidbodies.get_mut(*object) {
                    body.set_enabled(!body.is_enabled());
                }
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for ObjectToggle failed!");
            }
            LoraToMainCommand::TextGetBounds { uuid } => {
                let text = self.lora_texts.get(&uuid).unwrap();
                let bounds: [i32; 4] = [
                    text.bounds.top,
                    text.bounds.bottom,
                    text.bounds.left,
                    text.bounds.right,
                ];

                self.lora_rtrn
                    .send(MainToLoraCommand::ReturnTextGetBounds { bounds })
                    .expect("Sending ReturnTextGetBounds tx command failed!");
            }
            LoraToMainCommand::TextSetBounds {
                uuid,
                x,
                y,
                w,
                h,
                c,
            } => {
                let text: &mut LoraText = self.lora_texts.get_mut(&uuid).unwrap();
                let mut bounds = text.bounds;

                if c.contains("x") {
                    bounds.left = x;
                }
                if c.contains("y") {
                    bounds.left = y;
                }
                if c.contains("w") {
                    bounds.left = w;
                }
                if c.contains("h") {
                    bounds.left = h;
                }

                text.bounds = bounds;
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for ObjectForce failed!")
            }
            LoraToMainCommand::SoundPlay { uuid } => {
                let sound: &LoraSound = self.lora_sounds.get(&uuid).unwrap();
                self.sink.mixer().add(sound.source.clone());
                self.lora_rtrn
                    .send(MainToLoraCommand::Return)
                    .expect("Sending Return tx for SoundPlay failed!");
            }
        }
    }

    fn handle_lora_loop(&mut self, ctx: &mut crate::Parameters) {
        loop {
            select! {
                recv(self.lora_cmd) -> cmd => {
                    if let Ok(v) = cmd {
                        self.handle_lora_commands(v, ctx);
                    }
                }
                recv(self.lora_back) -> _ => {
                    break;
                }
            }
        }
    }
}
