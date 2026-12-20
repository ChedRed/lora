use std::io::Cursor;

use crossbeam::channel::{Receiver, Sender};
use mlua::{UserData, UserDataMethods};
use rodio::Decoder;

use crate::utils::{LoraToMainCommand, MainToLoraCommand};

#[derive(Clone)]
pub struct LoraSoundRef {
    pub uuid: u128,
    pub tx: Sender<LoraToMainCommand>,
    pub rx: Receiver<MainToLoraCommand>,
}

impl UserData for LoraSoundRef {
    fn add_fields<F: mlua::prelude::LuaUserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("id", |_, this| Ok(this.uuid));
    }

    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("play", |_, this, ()| {
            this.tx
                .send(LoraToMainCommand::SoundPlay { uuid: this.uuid })
                .expect("Sending SoundPlay tx command failed!");
            this.rx.recv().expect("Receiving rx failed!");
            Ok(())
        });
    }
}

pub struct LoraSound {
    pub source: rodio::source::Buffered<Decoder<Cursor<Box<[u8]>>>>,
}

impl LoraSound {
    pub fn new(source: rodio::source::Buffered<Decoder<Cursor<Box<[u8]>>>>) -> Self {
        Self { source }
    }
}
