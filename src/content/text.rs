use crossbeam::channel::{Receiver, Sender};
use glyphon::{Attrs, Buffer, Color, Metrics, TextBounds, cosmic_text::Align};
use mlua::{Table, UserData};

use crate::utils::{LoraToMainCommand, MainToLoraCommand, font::FontGod};

pub struct LoraTextRef {
    pub uuid: u128,
    pub tx: Sender<LoraToMainCommand>,
    pub rx: Receiver<MainToLoraCommand>,
}

impl UserData for LoraTextRef {
    fn add_fields<F: mlua::prelude::LuaUserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("id", |_, this| Ok(this.uuid));
        fields.add_field_function_get("bounds", |lua, this| {
            let that = this.borrow::<LoraTextRef>().unwrap();
            that.tx
                .send(LoraToMainCommand::TextGetBounds { uuid: that.uuid })
                .expect("Sending TextGetBounds tx command failed!");
            let mut real_bounds: [i32; 4] = [0, 0, 0, 0];
            match that.rx.recv().unwrap() {
                MainToLoraCommand::ReturnTextGetBounds { bounds } => {
                    real_bounds = bounds;
                }
                _ => {}
            }

            let store = lua.create_table().unwrap();
            store
                .raw_set("x", real_bounds[0])
                .expect("Setting x component of lua table failed!");
            store
                .raw_set("y", real_bounds[1])
                .expect("Setting y component of lua table failed!");
            store
                .raw_set("w", real_bounds[2])
                .expect("Setting w component of lua table failed!");
            store
                .raw_set("h", real_bounds[3])
                .expect("Setting h component of lua table failed!");

            let mt = lua.create_table()?;

            mt.raw_set("__index", store)
                .expect("Setting __index component of lua table failed!");

            let tx2 = that.tx.clone();
            let rx2 = that.rx.clone();

            mt.raw_set(
                "__newindex",
                lua.create_function(
                    // for SET
                    move |_, (this, key, value): (Table, String, i32)| {
                        this.raw_set(key.clone(), value)?;
                        let x = this.raw_get::<i32>("x").unwrap_or_default();
                        let y = this.raw_get::<i32>("y").unwrap_or_default();
                        let w = this.raw_get::<i32>("w").unwrap_or_default();
                        let h = this.raw_get::<i32>("h").unwrap_or_default();
                        tx2.send(LoraToMainCommand::TextSetBounds {
                            uuid: that.uuid,
                            x,
                            y,
                            w,
                            h,
                            c: key,
                        })
                        .expect("Sending ObjectSetWorld tx command failed!");
                        rx2.recv().expect("Receiving rx failed!");
                        Ok(())
                    },
                )?,
            )?;

            let pos = lua.create_table().unwrap();
            pos.set_metatable(Some(mt)).unwrap();

            Ok(pos)
        });
        // fields.add_field_function_get("size", |lua, this| Ok(()));
        // fields.add_field_function_get("color", |lua, this| Ok(()));
    }
}

pub struct LoraText {
    pub buffer: Buffer,
    pub text: String,
    pub size: f32,
    pub color: Color,
    pub position: [f32; 2],
    pub bounds: TextBounds,
    pub wrap: u8,  // 0x000: none (undef), 0x001: word, 0x010: char, 0x011: both
    pub align: u8, // 0x000: left (undef), 0x001: center, 0x010: right, 0x011: justified, 0x100: end
}

impl LoraText {
    pub fn new(
        fontgod: &mut FontGod,
        text: String,
        size: f32,
        color: u32,
        position: [f32; 2],
        text_bounds: Option<[i32; 4]>,
        wrap: u8,
        align: u8,
    ) -> Self {
        let mut buffer = Buffer::new(&mut fontgod.fonts, Metrics::relative(size, 1.)); // TODO: Allow wrap and line height to be defined
        let alignment = match align {
            1 => Align::Center,
            2 => Align::Right,
            3 => Align::Justified,
            4 => Align::End,
            _ => Align::Left,
        };

        buffer.set_text(
            text.as_str(),
            &Attrs::new()
                .family(glyphon::Family::SansSerif)
                .weight(glyphon::Weight::NORMAL),
            glyphon::Shaping::Advanced,
            Some(alignment),
        );

        buffer.shape_until_scroll(&mut fontgod.fonts, false);

        let mut bounds = TextBounds::default();
        if let Some(prebounds) = text_bounds {
            bounds = TextBounds {
                left: prebounds[0] as i32,
                top: prebounds[1] as i32,
                right: prebounds[2] as i32,
                bottom: prebounds[3] as i32,
            };
        }

        let color = Color { 0: color };

        Self {
            buffer,
            text,
            position,
            bounds,
            size,
            color,
            wrap,
            align,
        }
    }
}
