use crossbeam::channel::{Receiver, Sender};
use mlua::{Table, UserData, UserDataMethods};
use rapier2d::{
    dynamics::{RigidBodyBuilder, RigidBodyHandle, RigidBodySet},
    geometry::{ColliderBuilder, ColliderSet},
    math::Vec2,
};

use crate::utils::{LoraToMainCommand, MainToLoraCommand};

#[derive(Clone)]
pub struct LoraBorderRef {
    pub uuid: u128,
    pub tx: Sender<LoraToMainCommand>,
    pub rx: Receiver<MainToLoraCommand>,
}

impl UserData for LoraBorderRef {
    fn add_fields<F: mlua::prelude::LuaUserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("id", |_, this| Ok(this.uuid));

        fields.add_field_function_get("position", |lua, this| {
            let that = this.borrow::<LoraBorderRef>().unwrap();
            that.tx
                .send(LoraToMainCommand::BorderPosition { uuid: that.uuid })
                .expect("Sending BorderPosition tx command failed!");
            let mut real_position: [f32; 2] = [0., 0.];

            match that.rx.recv().unwrap() {
                MainToLoraCommand::ReturnBorderGetPosition { position } => {
                    real_position = position;
                }
                _ => {}
            }

            let store = lua.create_table().unwrap(); // TODO: move to a separate function
            store
                .raw_set("x", real_position[0])
                .expect("Setting x component of lua table failed!");
            store
                .raw_set("y", real_position[1])
                .expect("Setting y component of lua table failed!");

            let mt = lua.create_table()?;

            mt.raw_set("__index", store)
                .expect("Setting __index component of lua table failed!");

            let tx2 = that.tx.clone();
            let rx2 = that.rx.clone();

            mt.raw_set(
                "__newindex",
                lua.create_function(
                    // for SET
                    move |_, (this, key, value): (Table, String, f32)| {
                        this.raw_set(key, value)?;
                        let x = this.raw_get::<f32>("x").unwrap_or(0.);
                        let y = this.raw_get::<f32>("y").unwrap_or(0.);
                        tx2.send(LoraToMainCommand::BorderSetPosition {
                            uuid: that.uuid,
                            x,
                            y,
                        })
                        .expect("Sending BorderSetPosition tx command failed!");
                        rx2.recv().expect("Receiving rx failed!");
                        Ok(())
                    },
                )?,
            )?;

            let pos = lua.create_table()?;
            pos.set_metatable(Some(mt))?;

            Ok(pos)
        });
        fields.add_field_function_set("position", |_, this, nevw: Table| {
            let that = this.borrow::<LoraBorderRef>().unwrap();
            that.tx
                .send(LoraToMainCommand::BorderSetPosition {
                    uuid: that.uuid,
                    x: nevw.raw_get("x").unwrap(),
                    y: nevw.raw_get("y").unwrap(),
                })
                .expect("Sending BorderSetPosition tx command failed!");
            that.rx.recv().expect("Receiving rx failed!");
            Ok(())
        });

        fields.add_field_function_get("angle", |_, this| {
            let that = this.borrow::<LoraBorderRef>().unwrap();
            that.tx
                .send(LoraToMainCommand::BorderAngle { uuid: that.uuid })
                .expect("Sending BorderAngle tx command failed!");
            let mut real_angle: f32 = 0.;

            match that.rx.recv().unwrap() {
                MainToLoraCommand::ReturnBorderGetAngle { angle } => {
                    real_angle = angle;
                }
                _ => {}
            }

            Ok(real_angle)
        });
        fields.add_field_function_set("angle", |_, this, nevw: f32| {
            let that = this.borrow::<LoraBorderRef>().unwrap();
            that.tx
                .send(LoraToMainCommand::BorderSetAngle {
                    uuid: that.uuid,
                    r: nevw,
                })
                .expect("Sending BorderSetAngle tx command failed!");
            that.rx.recv().expect("Receiving rx failed!");
            Ok(())
        });
    }

    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("enable", |_, this, ()| {
            this.tx
                .send(LoraToMainCommand::BorderEnable { uuid: this.uuid })
                .expect("Sending BorderEnable tx command failed!");
            this.rx.recv().expect("Receiving rx failed!");
            Ok(())
        });
        methods.add_method("disable", |_, this, ()| {
            this.tx
                .send(LoraToMainCommand::BorderDisable { uuid: this.uuid })
                .expect("Sending BorderDisable tx command failed!");
            this.rx.recv().expect("Receiving rx failed!");
            Ok(())
        });
        methods.add_method("toggle", |_, this, ()| {
            this.tx
                .send(LoraToMainCommand::BorderToggle { uuid: this.uuid })
                .expect("Sending BorderToggle tx command failed!");
            this.rx.recv().expect("Receiving rx failed!");
            Ok(())
        });
    }
}

#[derive(Clone)]
pub struct LoraBorder {
    pub rigidhandle: RigidBodyHandle,
}

impl LoraBorder {
    pub fn new(
        uuid: u128,
        points: Vec<Vec2>,
        indices: Option<Vec<[u32; 2]>>,
        rigidbodies: &mut RigidBodySet,
        colliders: &mut ColliderSet,
    ) -> Self {
        let rb = RigidBodyBuilder::kinematic_position_based()
            .user_data(uuid)
            .build();

        let rigidhandle = rigidbodies.insert(rb);

        let collider = ColliderBuilder::polyline(points, indices).build();
        colliders.insert_with_parent(collider, rigidhandle, rigidbodies);

        Self {
            rigidhandle: rigidhandle,
        }
    }
}
