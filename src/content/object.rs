use crossbeam::channel::{Receiver, Sender};

use mlua::{Table, UserData, UserDataMethods};

use crate::utils::{LoraToMainCommand, MainToLoraCommand};

#[derive(Clone)]
pub struct LoraObjectRef {
    pub parent_uuid: u128,
    pub uuid: u128,
    pub tx: Sender<LoraToMainCommand>,
    pub rx: Receiver<MainToLoraCommand>,
}

impl UserData for LoraObjectRef {
    fn add_fields<F: mlua::prelude::LuaUserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("id", |_, this| Ok(this.uuid));

        fields.add_field_function_get("world", |lua, this| {
            let that = this.borrow::<LoraObjectRef>().unwrap();
            _ = that.tx.send(LoraToMainCommand::ObjectGetWorld {
                parent_uuid: that.parent_uuid,
                uuid: that.uuid,
            });
            let mut real_position: [f32; 2] = [0., 0.];
            match that.rx.recv().unwrap() {
                MainToLoraCommand::ReturnObjectGetWorld { position } => {
                    real_position = position;
                }
                _ => {}
            }

            let store = lua.create_table().unwrap();
            _ = store.raw_set("x", real_position[0]);
            _ = store.raw_set("y", real_position[1]);

            let mt = lua.create_table()?;

            _ = mt.raw_set("__index", store);

            let tx2 = that.tx.clone();
            let rx2 = that.rx.clone();

            mt.raw_set(
                "__newindex",
                lua.create_function(
                    // for SET
                    move |_, (this, key, value): (Table, String, f32)| {
                        this.raw_set(key.clone(), value)?;
                        let x = this.raw_get::<f32>("x").unwrap_or_default();
                        let y = this.raw_get::<f32>("y").unwrap_or_default();
                        _ = tx2.send(LoraToMainCommand::ObjectSetWorld {
                            parent_uuid: that.parent_uuid,
                            uuid: that.uuid,
                            x,
                            y,
                            c: key,
                        });
                        _ = rx2.recv();
                        Ok(())
                    },
                )?,
            )?;

            let pos = lua.create_table().unwrap();
            pos.set_metatable(Some(mt)).unwrap();

            Ok(pos)
        });

        fields.add_field_function_set("world", |_, this, nevw: Table| {
            let that = this.borrow::<LoraObjectRef>().unwrap();

            let x = nevw.raw_get::<f32>("x");
            let y = nevw.raw_get::<f32>("y");

            let mut c: String = String::new();

            if x.is_ok() {
                c += "x";
            }
            if y.is_ok() {
                c += "y";
            }

            _ = that.tx.send(LoraToMainCommand::ObjectSetWorld {
                parent_uuid: that.parent_uuid,
                uuid: that.uuid,
                x: x.unwrap_or_default(),
                y: y.unwrap_or_default(),
                c,
            });
            _ = that.rx.recv();
            Ok(())
        });

        fields.add_field_function_get("position", |lua, this| {
            let that = this.borrow::<LoraObjectRef>().unwrap();
            _ = that.tx.send(LoraToMainCommand::ObjectGetPosition {
                parent_uuid: that.parent_uuid,
                uuid: that.uuid,
            });
            let mut real_position: [f32; 2] = [0., 0.];
            match that.rx.recv().unwrap() {
                MainToLoraCommand::ReturnObjectGetPosition { position } => {
                    real_position = position;
                }
                _ => {}
            }

            let store = lua.create_table().unwrap();
            _ = store.raw_set("x", real_position[0]);
            _ = store.raw_set("y", real_position[1]);

            let mt = lua.create_table().unwrap();

            _ = mt.raw_set("__index", store);

            let tx2 = that.tx.clone();
            let rx2 = that.rx.clone();

            mt.raw_set(
                "__newindex",
                lua.create_function(
                    // for SET
                    move |_, (this, key, value): (Table, String, f32)| {
                        this.raw_set(key.clone(), value)?;
                        let x = this.raw_get::<f32>("x").unwrap_or_default();
                        let y = this.raw_get::<f32>("y").unwrap_or_default();
                        _ = tx2.send(LoraToMainCommand::ObjectSetPosition {
                            parent_uuid: that.parent_uuid,
                            uuid: that.uuid,
                            x,
                            y,
                            c: key,
                        });
                        _ = rx2.recv();
                        Ok(())
                    },
                )?,
            )?;

            let pos = lua.create_table().unwrap();
            pos.set_metatable(Some(mt)).unwrap();

            Ok(pos)
        });

        fields.add_field_function_set("position", |_, this, nevw: Table| {
            let that = this.borrow::<LoraObjectRef>().unwrap();

            let x = nevw.raw_get::<f32>("x");
            let y = nevw.raw_get::<f32>("y");

            let mut c: String = String::new();

            if x.is_ok() {
                c += "x";
            }
            if y.is_ok() {
                c += "y";
            }

            _ = that.tx.send(LoraToMainCommand::ObjectSetPosition {
                parent_uuid: that.parent_uuid,
                uuid: that.uuid,
                x: x.unwrap_or_default(),
                y: y.unwrap_or_default(),
                c,
            });
            _ = that.rx.recv();
            Ok(())
        });

        fields.add_field_function_get("motion", |lua, this| {
            let that = this.borrow::<LoraObjectRef>().unwrap();
            _ = that.tx.send(LoraToMainCommand::ObjectGetMotion {
                parent_uuid: that.parent_uuid,
                uuid: that.uuid,
            });
            let mut real_motion: [f32; 3] = [0., 0., 0.];
            match that.rx.recv().unwrap() {
                MainToLoraCommand::ReturnObjectGetMotion { motion } => {
                    real_motion = motion;
                }
                _ => {}
            }

            let store = lua.create_table().unwrap();
            _ = store.raw_set("x", real_motion[0]);
            _ = store.raw_set("y", real_motion[1]);
            _ = store.raw_set("r", real_motion[2]);

            let mt = lua.create_table()?;

            _ = mt.raw_set("__index", store);

            let tx2 = that.tx.clone();
            let rx2 = that.rx.clone();

            mt.raw_set(
                "__newindex",
                lua.create_function(
                    // for SET
                    move |_, (this, key, value): (Table, String, f32)| {
                        this.raw_set(key.clone(), value)?; // TODO: add tests to check key
                        let x = this.raw_get::<f32>("x").unwrap_or_default();
                        let y = this.raw_get::<f32>("y").unwrap_or_default();
                        let r = this.raw_get::<f32>("r").unwrap_or_default();
                        _ = tx2.send(LoraToMainCommand::ObjectSetMotion {
                            // TODO: Implement partial/component function
                            parent_uuid: that.parent_uuid,
                            uuid: that.uuid,
                            x,
                            y,
                            r,
                            c: key,
                        });
                        _ = rx2.recv();
                        Ok(())
                    },
                )?,
            )?;

            let pos = lua.create_table().unwrap();
            pos.set_metatable(Some(mt)).unwrap();

            Ok(pos)
        });

        fields.add_field_function_set("motion", |_, this, nevw: Table| {
            let that = this.borrow::<LoraObjectRef>().unwrap();
            let x = nevw.raw_get::<f32>("x");
            let y = nevw.raw_get::<f32>("y");
            let r = nevw.raw_get::<f32>("r");

            let mut c: String = String::new();

            if x.is_ok() {
                c += "x";
            }
            if y.is_ok() {
                c += "y";
            }
            if r.is_ok() {
                c += "r";
            }

            _ = that.tx.send(LoraToMainCommand::ObjectSetMotion {
                parent_uuid: that.parent_uuid,
                uuid: that.uuid,
                x: x.unwrap_or_default(),
                y: y.unwrap_or_default(),
                r: r.unwrap_or_default(),
                c,
            });
            _ = that.rx.recv();
            Ok(())
        });

        fields.add_field_function_get("angle", |_, this| {
            let that = this.borrow::<LoraObjectRef>().unwrap();
            _ = that.tx.send(LoraToMainCommand::ObjectAngle {
                parent_uuid: that.parent_uuid,
                uuid: that.uuid,
            });
            let mut real_angle: f32 = 0.;
            match that.rx.recv().unwrap() {
                MainToLoraCommand::ReturnObjectGetAngle { angle } => {
                    real_angle = angle;
                }
                _ => {}
            }
            Ok(real_angle)
        });

        fields.add_field_function_set("angle", |_, this, r| {
            let that = this.borrow::<LoraObjectRef>().unwrap();
            _ = that.tx.send(LoraToMainCommand::ObjectSetAngle {
                parent_uuid: that.parent_uuid,
                uuid: that.uuid,
                r,
            });
            _ = that.rx.recv();
            Ok(())
        });
    }
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("id", |_, this, ()| Ok(this.uuid));
        methods.add_method("impulse", |_, this, (x, y)| {
            _ = this.tx.send(LoraToMainCommand::ObjectImpulse {
                parent_uuid: this.parent_uuid,
                uuid: this.uuid,
                x,
                y,
            });
            _ = this.rx.recv();
            Ok(())
        });
        methods.add_method("force", |_, this, (x, y)| {
            _ = this.tx.send(LoraToMainCommand::ObjectForce {
                parent_uuid: this.parent_uuid,
                uuid: this.uuid,
                x,
                y,
            });
            _ = this.rx.recv();
            Ok(())
        });
        methods.add_method("shove", |_, this, (x1, y1, x2, y2)| {
            _ = this.tx.send(LoraToMainCommand::ObjectShove {
                parent_uuid: this.parent_uuid,
                uuid: this.uuid,
                x1,
                y1,
                x2,
                y2,
            });
            _ = this.rx.recv();
            Ok(())
        });
        methods.add_method("torque", |_, this, r| {
            _ = this.tx.send(LoraToMainCommand::ObjectTorque {
                parent_uuid: this.parent_uuid,
                uuid: this.uuid,
                r,
            });
            _ = this.rx.recv();
            Ok(())
        });
        methods.add_method("show", |_, this, ()| {
            _ = this.tx.send(LoraToMainCommand::ObjectShow {
                parent_uuid: this.parent_uuid,
                uuid: this.uuid,
            });
            _ = this.rx.recv();
            Ok(())
        });
        methods.add_method("hide", |_, this, ()| {
            _ = this.tx.send(LoraToMainCommand::ObjectHide {
                parent_uuid: this.parent_uuid,
                uuid: this.uuid,
            });
            _ = this.rx.recv();
            Ok(())
        });
        methods.add_method("enable", |_, this, ()| {
            _ = this.tx.send(LoraToMainCommand::ObjectEnable {
                parent_uuid: this.parent_uuid,
                uuid: this.uuid,
            });
            _ = this.rx.recv();
            Ok(())
        });
        methods.add_method("disable", |_, this, ()| {
            _ = this.tx.send(LoraToMainCommand::ObjectDisable {
                parent_uuid: this.parent_uuid,
                uuid: this.uuid,
            });
            _ = this.rx.recv();
            Ok(())
        });
        methods.add_method("toggle", |_, this, ()| {
            _ = this.tx.send(LoraToMainCommand::ObjectToggle {
                parent_uuid: this.parent_uuid,
                uuid: this.uuid,
            });
            _ = this.rx.recv();
            Ok(())
        });
    }
}
