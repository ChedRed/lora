use crossbeam::channel::{Receiver, Sender};
use mlua::{UserData, UserDataMethods};
use rapier2d::{
    dynamics::{RigidBody, RigidBodyBuilder, RigidBodyHandle, RigidBodySet},
    geometry::{ColliderBuilder, ColliderSet},
    math::Vec2,
    pipeline::ActiveEvents,
};

use crate::{
    content::{collider::LoraCollider, object::LoraObjectRef, shape::LoraShape},
    utils::{Location, LoraToMainCommand, MainToLoraCommand},
};
use wgpu::{naga::FastHashMap, util::DeviceExt};

#[derive(Clone)]
pub struct LoraSpawnerRef {
    pub uuid: u128,
    pub tx: Sender<LoraToMainCommand>,
    pub rx: Receiver<MainToLoraCommand>,
}

impl UserData for LoraSpawnerRef {
    fn add_fields<F: mlua::prelude::LuaUserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("id", |_, this| Ok(this.uuid));
    }
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("spawn", |_, this, (x, y, r)| {
            this.tx
                .send(LoraToMainCommand::SpawnerSpawn {
                    uuid: this.uuid,
                    x,
                    y,
                    r,
                })
                .expect("Sending SpawnerSpawn tx command failed!");
            let mut real_object: Option<LoraObjectRef> = None;
            match this.rx.recv().unwrap() {
                MainToLoraCommand::ReturnNewObject { object } => {
                    real_object = Some(object);
                }
                _ => {}
            }
            Ok(real_object)
        });
    }
}

pub struct LoraSpawner {
    pub indices: u32,
    pub locations: FastHashMap<u128, Location>,
    pub vertex_buffer: Option<wgpu::Buffer>,
    pub index_buffer: Option<wgpu::Buffer>,
    pub location_buffer: Option<wgpu::Buffer>,
    pub texture_bind_group: Option<wgpu::BindGroup>,
    render: bool,

    pub hull: Option<ColliderBuilder>,
    pub center: Option<(f32, f32)>,
    pub rigidhandles: FastHashMap<u128, RigidBodyHandle>,
    collision: String,
    collide: bool,

    pub status: FastHashMap<u128, bool>,
}

impl LoraSpawner {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        sampler: &wgpu::Sampler,
        texture_layout: &wgpu::BindGroupLayout,
        shape: Option<LoraShape>,
        collider: Option<LoraCollider>,
    ) -> Self {
        let mut points: Vec<Vec2> = Vec::new();
        let mut hull: Option<ColliderBuilder> = None;
        let mut center: Option<(f32, f32)> = None;
        let rigidhandles: FastHashMap<u128, RigidBodyHandle> = FastHashMap::default();
        let mut collide: bool = false;
        let mut collision: String = "static".to_string();
        if let Some(real_collider) = collider {
            collision = real_collider.collision;
            collide = true;
            for vertex in real_collider.vertices.iter() {
                points.push(Vec2 {
                    x: vertex.position[0],
                    y: vertex.position[1],
                })
            }

            hull = Some(
                ColliderBuilder::convex_hull(&points.clone().into_boxed_slice())
                    .unwrap()
                    .restitution(0.2)
                    .friction(1.)
                    .density(1.)
                    .active_events(ActiveEvents::COLLISION_EVENTS),
            );

            let precenter = hull.clone().unwrap().build().mass_properties().local_com;
            center = Some((precenter.x, precenter.y));
        }

        let mut indices: u32 = 0;
        let locations: FastHashMap<u128, Location> = FastHashMap::default();
        let mut index_buffer: Option<wgpu::Buffer> = None;
        let mut vertex_buffer: Option<wgpu::Buffer> = None;
        let mut location_buffer: Option<wgpu::Buffer> = None;
        let mut texture_bind_group: Option<wgpu::BindGroup> = None;
        let mut render: bool = false;
        if let Some(real_shape) = shape {
            render = true;
            indices = real_shape.indices.len() as u32;
            index_buffer = Some(
                device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Index Buffer"),
                    contents: bytemuck::cast_slice(&real_shape.indices),
                    usage: wgpu::BufferUsages::INDEX,
                }),
            );

            vertex_buffer = Some(
                device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Vertex Buffer"),
                    contents: bytemuck::cast_slice(&real_shape.vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                }),
            );

            location_buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Location Buffer"),
                size: (size_of::<Location>() * 200) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));

            let mut texture_size: (u32, u32) = (1, 1);

            if real_shape.texture_bytes.is_some() {
                texture_size = real_shape.texture_dimensions.unwrap();
            }

            let gpu_texture_size = wgpu::Extent3d {
                width: texture_size.0,
                height: texture_size.1,
                depth_or_array_layers: 1,
            };

            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Lora Texture"),
                size: gpu_texture_size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });

            let mut real_bytes: Vec<u8> = vec![255u8, 255u8, 255u8, 255u8];
            if real_shape.texture_bytes.is_some() {
                real_bytes = real_shape.texture_bytes.unwrap();
            }

            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &real_bytes.into_boxed_slice(),
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * texture_size.0),
                    rows_per_image: Some(texture_size.1),
                },
                gpu_texture_size,
            );

            let texture_view = texture.create_view(&wgpu::TextureViewDescriptor::default());

            texture_bind_group = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Lora Texture Bind Group"),
                layout: &texture_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&texture_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&sampler),
                    },
                ],
            }));
        }

        let status: FastHashMap<u128, bool> = FastHashMap::default();

        Self {
            indices,
            locations,
            vertex_buffer,
            index_buffer,
            location_buffer,
            texture_bind_group,
            render,

            hull,
            center,
            rigidhandles,
            collision,
            collide,

            status,
        }
    }

    pub fn spawn(
        &mut self,
        uuid: u128,
        x: f32,
        y: f32,
        rotation: f32,
        rigidbodies: &mut RigidBodySet,
        colliders: &mut ColliderSet,
    ) {
        if self.render {
            self.locations.insert(
                uuid,
                Location {
                    position: [x, y],
                    rotation: [rotation, 0.],
                },
            );
        }
        if self.collide {
            let rb: RigidBody;
            if self.collision == "static" {
                rb = RigidBodyBuilder::fixed()
                    .translation(Vec2 { x, y })
                    .rotation(rotation)
                    .user_data(uuid)
                    .build();
            } else if self.collision == "diaxial" {
                rb = RigidBodyBuilder::dynamic()
                    .translation(Vec2 { x, y })
                    .rotation(rotation)
                    .ccd_enabled(true)
                    .lock_rotations()
                    .user_data(uuid)
                    .build();
            } else {
                rb = RigidBodyBuilder::dynamic()
                    .translation(Vec2 { x, y })
                    .rotation(rotation)
                    .ccd_enabled(true)
                    .user_data(uuid)
                    .build();
            }
            let rb_handle = rigidbodies.insert(rb);
            self.rigidhandles.insert(uuid, rb_handle);

            if let Some(hullshape) = self.hull.as_mut() {
                colliders.insert_with_parent(hullshape.clone(), rb_handle, rigidbodies);
            }
        }

        self.status.insert(uuid, true);
    }

    pub fn renderable(&self) -> bool {
        self.render
    }

    pub fn collidable(&self) -> bool {
        self.collide
    }
}
