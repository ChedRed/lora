use crossbeam::channel::{Receiver, Sender};
use mlua::{Function, UserDataRef};

use crate::{
    content::{
        border::LoraBorderRef, collider::LoraColliderRef, shape::LoraShapeRef, sound::LoraSoundRef,
        spawner::LoraSpawnerRef, text::LoraTextRef,
    },
    utils::{
        LoraToMainCall, LoraToMainCommand, MainToLoraCall, MainToLoraCommand, fatal,
        print::{serorln, vbosln},
    },
};

pub struct Lora {
    _lua: mlua::Lua,
    main_call: Receiver<MainToLoraCall>,
    main_back: Sender<LoraToMainCall>,

    lora_load: Option<mlua::Function>,
    lora_resized: Option<mlua::Function>,
    lora_keypressed: Option<mlua::Function>,
    lora_keyreleased: Option<mlua::Function>,
    lora_mousepressed: Option<mlua::Function>,
    lora_mousereleased: Option<mlua::Function>,
    lora_mousemoved: Option<mlua::Function>,
    lora_mousescrolled: Option<mlua::Function>,
    lora_collision: Option<mlua::Function>,
    lora_update: Option<mlua::Function>,
    lora_render: Option<mlua::Function>,
    lora_exit: Option<mlua::Function>,
}

impl Lora {
    pub fn new(
        code: String,
        verbose: bool,
        main_cmd: Sender<LoraToMainCommand>,
        main_rtrn: Receiver<MainToLoraCommand>,
        main_call: Receiver<MainToLoraCall>,
        main_back: Sender<LoraToMainCall>,
    ) -> Self {
        let lua = mlua::Lua::new();
        let lora = lua.create_table().unwrap();

        let set = lua.create_table().unwrap();
        let set_physics = lua.create_table().unwrap();
        set_physics
            .set(
                "gravity",
                lua.create_function({
                    let tx = main_cmd.clone();
                    let rx = main_rtrn.clone(); // lora.set.physics.gravity
                    move |_, (x, y)| {
                        tx.send(LoraToMainCommand::SetPhysicsGravity { x, y })
                            .expect("Sending SetPhysicsGravity tx command failed!");
                        rx.recv().expect("Receiving rx failed!");
                        Ok(())
                    }
                })
                .unwrap(),
            )
            .expect("Creating lora.set.physics.gravity function failed!");
        set_physics
            .set(
                "hertz",
                lua.create_function({
                    let tx = main_cmd.clone();
                    let rx = main_rtrn.clone(); // lora.set.physics.hertz
                    move |_, hz| {
                        tx.send(LoraToMainCommand::SetPhysicsHertz { hz })
                            .expect("Sending SetPhysicsHertz tx command failed!");
                        rx.recv().expect("Receiving rx failed!");
                        Ok(())
                    }
                })
                .unwrap(),
            )
            .expect("Creating lora.set.physics.hertz function failed!");
        let set_window = lua.create_table().unwrap();
        set_window
            .set(
                "title",
                lua.create_function({
                    let tx = main_cmd.clone();
                    let rx = main_rtrn.clone(); // lora.set.window.title
                    move |_, text| {
                        tx.send(LoraToMainCommand::SetWindowTitle { text })
                            .expect("Sending SetWindowTitle tx command failed!");
                        rx.recv().expect("Receiving rx failed!");
                        Ok(())
                    }
                })
                .unwrap(),
            )
            .expect("Creating lora.set.window.title function failed!");
        set_window
            .set(
                "size",
                lua.create_function({
                    let tx = main_cmd.clone();
                    let rx = main_rtrn.clone(); // lora.set.window.size
                    move |_, (w, h)| {
                        tx.send(LoraToMainCommand::SetWindowSize { w, h })
                            .expect("Sending SetWindowSize tx command failed!");
                        rx.recv().expect("Receiving rx failed!");
                        Ok(())
                    }
                })
                .unwrap(),
            )
            .expect("Creating lora.set.window.size function failed!");
        set_window
            .set(
                "resizable",
                lua.create_function({
                    let tx = main_cmd.clone();
                    let rx = main_rtrn.clone(); // lora.set.window.resizable
                    move |_, is| {
                        tx.send(LoraToMainCommand::SetWindowResizable { is })
                            .expect("Sending SetWindowResizable tx command failed!");
                        rx.recv().expect("Receiving rx failed!");
                        Ok(())
                    }
                })
                .unwrap(),
            )
            .expect("Creating lora.set.window.resizable function failed!");
        let set_camera = lua.create_table().unwrap();
        set_camera
            .set(
                "position",
                lua.create_function({
                    let tx = main_cmd.clone();
                    let rx = main_rtrn.clone(); // lora.set.camera.position
                    move |_, (x, y)| {
                        tx.send(LoraToMainCommand::SetCameraPosition { x, y })
                            .expect("Sending SetCameraPosition tx command failed!");
                        rx.recv().expect("Receiving rx failed!");
                        Ok(())
                    }
                })
                .unwrap(),
            )
            .expect("Creating lora.set.camera.position function failed!");
        set_camera
            .set(
                "scale",
                lua.create_function({
                    let tx = main_cmd.clone();
                    let rx = main_rtrn.clone(); // lora.set.camera.scale
                    move |_, (w, h)| {
                        tx.send(LoraToMainCommand::SetCameraScale { w, h })
                            .expect("Sending SetCameraScale tx command failed!");
                        rx.recv().expect("Receiving rx failed!");
                        Ok(())
                    }
                })
                .unwrap(),
            )
            .expect("Creating lora.set.camera.scale function failed!");

        let get = lua.create_table().unwrap();
        let get_window = lua.create_table().unwrap();
        get_window
            .set(
                "size",
                lua.create_function({
                    let tx = main_cmd.clone();
                    let rx = main_rtrn.clone(); // lora.get.window.size
                    move |_, ()| {
                        let mut nw: u32 = 0;
                        let mut nh: u32 = 0;
                        tx.try_send(LoraToMainCommand::GetWindowSize)
                            .expect("Sending GetWindowSize tx command failed!");
                        match rx.recv().unwrap() {
                            MainToLoraCommand::ReturnGetWindowSize { w, h } => {
                                nw = w;
                                nh = h;
                            }
                            _ => {}
                        }
                        Ok((nw, nh))
                    }
                })
                .unwrap(),
            )
            .expect("Creating lora.set.window.size function failed!");
        let get_key = lua.create_table().unwrap();
        get_key
            .set(
                "state",
                lua.create_function({
                    let tx = main_cmd.clone();
                    let rx = main_rtrn.clone(); // lora.get.key.state
                    move |_, key| {
                        let mut pressed: bool = false;
                        tx.try_send(LoraToMainCommand::GetKeyPressed { key })
                            .expect("Sending GetKeyPressed tx command failed!");
                        match rx.recv().unwrap() {
                            MainToLoraCommand::ReturnKeyPressed { key } => {
                                pressed = key;
                            }
                            _ => {}
                        }
                        Ok(pressed)
                    }
                })
                .unwrap(),
            )
            .expect("Creating lora.get.key.state function failed!");
        let get_camera = lua.create_table().unwrap();
        get_camera
            .set(
                "position",
                lua.create_function({
                    let tx = main_cmd.clone();
                    let rx = main_rtrn.clone(); // lora.get.camera.position
                    move |_, ()| {
                        let mut position: [f32; 2] = [0., 0.];
                        tx.try_send(LoraToMainCommand::GetCameraPosition)
                            .expect("Sending GetCameraPosition tx command failed!");
                        match rx.recv().unwrap() {
                            MainToLoraCommand::ReturnCameraPosition { x, y } => {
                                position = [x, y];
                            }
                            _ => {}
                        }
                        Ok(position)
                    }
                })
                .unwrap(),
            )
            .expect("Creating lora.get.camera.position function failed!");
        get_camera
            .set(
                "scale",
                lua.create_function({
                    let tx = main_cmd.clone();
                    let rx = main_rtrn.clone(); // lora.get.camera.scale
                    move |_, ()| {
                        let mut scale: [f32; 2] = [0., 0.];
                        tx.try_send(LoraToMainCommand::GetCameraScale)
                            .expect("Sending GetCameraScale tx command failed!");
                        match rx.recv().unwrap() {
                            MainToLoraCommand::ReturnCameraScale { w, h } => {
                                scale = [w, h];
                            }
                            _ => {}
                        }
                        Ok(scale)
                    }
                })
                .unwrap(),
            )
            .expect("Creating lora.get.camera.scale function failed!");

        let new = lua.create_table().unwrap();
        new.set(
            "border",
            lua.create_function({
                let tx = main_cmd.clone();
                let rx = main_rtrn.clone(); // lora.new.border

                move |_, (points, indices)| {
                    tx.send(LoraToMainCommand::NewBorder { points, indices })
                        .expect("Sending NewBorder tx command failed!");
                    let mut new_border: Option<LoraBorderRef> = None;
                    match rx.recv().unwrap() {
                        MainToLoraCommand::ReturnNewBorder { border } => {
                            new_border = Some(border);
                        }
                        _ => {}
                    }
                    Ok(new_border)
                }
            })
            .unwrap(),
        )
        .expect("Creating lora.new.border function failed!");
        new.set(
            "image",
            lua.create_function({
                let tx = main_cmd.clone();
                let rx = main_rtrn.clone(); // lora.new.image
                move |_, (image, scale)| {
                    tx.send(LoraToMainCommand::NewImage { image, scale })
                        .expect("Sending NewImage tx command failed!");
                    let mut new_image: Option<LoraShapeRef> = None;
                    match rx.recv().unwrap() {
                        MainToLoraCommand::ReturnNewImage { image } => {
                            new_image = Some(image);
                        }
                        _ => {}
                    }

                    Ok(new_image)
                }
            })
            .unwrap(),
        )
        .expect("Creating lora.new.shape function failed!");
        new.set(
            "shape",
            lua.create_function({
                let tx = main_cmd.clone();
                let rx = main_rtrn.clone(); // lora.new.shape
                move |_, (kind, w, h, color)| {
                    tx.send(LoraToMainCommand::NewShape { kind, w, h, color })
                        .expect("Sending NewShape tx command failed!");
                    let mut new_shape: Option<LoraShapeRef> = None;
                    match rx.recv().unwrap() {
                        MainToLoraCommand::ReturnNewShape { shape } => {
                            new_shape = Some(shape);
                        }
                        _ => {}
                    }

                    Ok(new_shape)
                }
            })
            .unwrap(),
        )
        .expect("Creating lora.new.shape function failed!");
        new.set(
            "mesh",
            lua.create_function({
                let tx = main_cmd.clone();
                let rx = main_rtrn.clone(); // lora.new.mesh
                move |_, (vertices, indices): (Vec<[f32; 8]>, Vec<u32>)| {
                    tx.send(LoraToMainCommand::NewMesh {
                        vertices: vertices.clone(),
                        indices,
                    })
                    .expect("Sending NewMesh tx command failed!");
                    let mut new_mesh: Option<LoraShapeRef> = None;
                    match rx.recv().unwrap() {
                        MainToLoraCommand::ReturnNewMesh { mesh } => {
                            new_mesh = Some(mesh);
                        }
                        _ => {}
                    }

                    Ok(new_mesh)
                }
            })
            .unwrap(),
        )
        .expect("Creating lora.new.mesh function failed!");
        new.set(
            "collider",
            lua.create_function({
                let tx = main_cmd.clone();
                let rx = main_rtrn.clone(); // lora.new.collider
                move |_, (shape, collision): (UserDataRef<LoraShapeRef>, String)| {
                    tx.send(LoraToMainCommand::NewCollider {
                        shape: shape.clone(),
                        collision,
                    })
                    .expect("Sending NewCollider tx command failed!");
                    let mut new_collider: Option<LoraColliderRef> = None;
                    match rx.recv().unwrap() {
                        MainToLoraCommand::ReturnNewCollider { collider } => {
                            new_collider = Some(collider);
                        }
                        _ => {}
                    }

                    Ok(new_collider)
                }
            })
            .unwrap(),
        )
        .expect("Creating lora.new.collider function failed!");
        new.set(
            "spawner",
            lua.create_function({
                let tx = main_cmd.clone();
                let rx = main_rtrn.clone(); // lora.new.spawner
                move |_,
                      (shape, collider): (
                    Option<UserDataRef<LoraShapeRef>>,
                    Option<UserDataRef<LoraColliderRef>>,
                )| {
                    tx.send(LoraToMainCommand::NewSpawner {
                        shape: shape.as_deref().cloned(),
                        collider: collider.as_deref().cloned(),
                    })
                    .expect("Sending NewSpawner tx command failed!");
                    let mut new_spawner: Option<LoraSpawnerRef> = None;
                    match rx.recv().unwrap() {
                        MainToLoraCommand::ReturnNewSpawner { spawner } => {
                            new_spawner = Some(spawner);
                        }
                        _ => {}
                    }

                    Ok(new_spawner)
                }
            })
            .unwrap(),
        )
        .expect("Creating lora.new.spawner function failed!");
        new.set(
            "sound",
            lua.create_function({
                let tx = main_cmd.clone();
                let rx = main_rtrn.clone(); // lora.new.sound
                move |_, sound| {
                    tx.send(LoraToMainCommand::NewSound { sound })
                        .expect("Sending NewSound tx command failed!");
                    let mut new_sound: Option<LoraSoundRef> = None;
                    match rx.recv().unwrap() {
                        MainToLoraCommand::ReturnNewSound { sound } => {
                            new_sound = Some(sound);
                        }
                        _ => {}
                    }

                    Ok(new_sound)
                }
            })
            .unwrap(),
        )
        .expect("Creating lora.new.sound function failed!");
        new.set(
            "text",
            lua.create_function({
                let tx = main_cmd.clone();
                let rx = main_rtrn.clone(); // lora.new.text
                move |_, (text, position, bounds, size, color, wrap, align)| {
                    tx.send(LoraToMainCommand::NewText {
                        text,
                        position,
                        bounds,
                        size,
                        color,
                        wrap,
                        align,
                    })
                    .expect("Sending NewText tx command failed!");
                    let mut new_text: Option<LoraTextRef> = None;
                    match rx.recv().unwrap() {
                        MainToLoraCommand::ReturnNewText { text } => {
                            new_text = Some(text);
                        }
                        _ => {}
                    }

                    Ok(new_text)
                }
            })
            .unwrap(),
        )
        .expect("Creating lora.new.text function failed!");

        let draw = lua.create_table().unwrap();
        draw.set(
            "rect",
            lua.create_function({
                let tx = main_cmd.clone();
                let rx = main_rtrn.clone(); // lora.draw.rect
                move |_, (x, y, w, h, r, color): (f32, f32, f32, f32, f32, [f32; 4])| {
                    tx.send(LoraToMainCommand::DrawPrimitive {
                        x,
                        y,
                        w,
                        h,
                        r: r.to_radians(),
                        color,
                        label: 0,
                    })
                    .expect("Sending DrawPrimitive (rect) tx command failed!");
                    rx.recv().expect("Receiving rx failed!");
                    Ok(())
                }
            })
            .unwrap(),
        )
        .expect("Creating lora.draw.rect function failed!");
        draw.set(
            "circle",
            lua.create_function({
                let tx = main_cmd.clone();
                let rx = main_rtrn.clone(); // lora.draw.circle
                move |_, (x, y, r, color): (f32, f32, f32, [f32; 4])| {
                    tx.send(LoraToMainCommand::DrawPrimitive {
                        x,
                        y,
                        w: 0.,
                        h: 0.,
                        r,
                        color,
                        label: 1,
                    })
                    .expect("Sending DrawPrimitive (circle) tx command failed!");
                    rx.recv().expect("Receiving rx failed!");
                    Ok(())
                }
            })
            .unwrap(),
        )
        .expect("Creating lora.draw.circle function failed!");
        draw.set(
            "line",
            lua.create_function({
                let tx = main_cmd.clone();
                let rx = main_rtrn.clone(); // lora.draw.line
                move |_, (x1, y1, x2, y2, r, color): (f32, f32, f32, f32, f32, [f32; 4])| {
                    tx.send(LoraToMainCommand::DrawPrimitive {
                        x: x1,
                        y: y1,
                        w: x2,
                        h: y2,
                        r: r.to_radians(),
                        color,
                        label: 2,
                    })
                    .expect("Sending DrawPrimitive (line) tx command failed!");
                    rx.recv().expect("Receiving rx failed!");
                    Ok(())
                }
            })
            .unwrap(),
        )
        .expect("Creating lora.draw.line function failed!");

        set.set("window", set_window)
            .expect("Setting lora.set.window function set failed!");
        set.set("physics", set_physics)
            .expect("Setting lora.set.physics function set failed!");
        set.set("camera", set_camera)
            .expect("Setting lora.set.camera function set failed!");

        get.set("window", get_window)
            .expect("Setting lora.get.window function set failed!");
        get.set("camera", get_camera)
            .expect("Setting lora.get.camera function set failed!");
        get.set("key", get_key)
            .expect("Setting lora.get.key function set failed!");

        lora.set("set", set)
            .expect("Setting lora.set function set failed!");
        lora.set("get", get)
            .expect("Setting lora.get function set failed!");
        lora.set("draw", draw)
            .expect("Setting lora.draw function set failed!");
        lora.set("new", new)
            .expect("Setting lora.new function set failed!");

        lua.globals()
            .set("lora", lora.clone())
            .expect("Setting lora function set failed!");
        match lua.load(code).exec() {
            Ok(()) => {
                if verbose {
                    vbosln("Successfully loaded code");
                }
            }
            Err(e) => {
                serorln(e.to_string());
                fatal(3);
            }
        }
        let lhk: mlua::Table = lua.globals().get("lora").unwrap();

        let mut lora_load: Option<mlua::Function> = None;
        let mut lora_resized: Option<mlua::Function> = None;
        let mut lora_keypressed: Option<mlua::Function> = None;
        let mut lora_keyreleased: Option<mlua::Function> = None;
        let mut lora_mousepressed: Option<mlua::Function> = None;
        let mut lora_mousereleased: Option<mlua::Function> = None;
        let mut lora_mousemoved: Option<mlua::Function> = None;
        let mut lora_mousescrolled: Option<mlua::Function> = None;
        let mut lora_collision: Option<mlua::Function> = None;
        let mut lora_update: Option<mlua::Function> = None;
        let mut lora_render: Option<mlua::Function> = None;
        let mut lora_exit: Option<mlua::Function> = None;

        match lhk.get::<Function>("load") {
            Ok(func) => {
                lora_load = Some(func);
                if verbose {
                    vbosln("Loaded function 'Load'");
                }
            }
            _ => {}
        }
        match lhk.get::<Function>("resized") {
            Ok(func) => {
                lora_resized = Some(func);
                if verbose {
                    vbosln("Loaded function 'Resized'");
                }
            }
            _ => {}
        }
        match lhk.get::<Function>("keypressed") {
            Ok(func) => {
                lora_keypressed = Some(func);
                if verbose {
                    vbosln("Loaded function 'KeyPressed'");
                }
            }
            _ => {}
        }
        match lhk.get::<Function>("keyreleased") {
            Ok(func) => {
                lora_keyreleased = Some(func);
                if verbose {
                    vbosln("Loaded function 'KeyReleased'");
                }
            }
            _ => {}
        }
        match lhk.get::<Function>("mousepressed") {
            Ok(func) => {
                lora_mousepressed = Some(func);
                if verbose {
                    vbosln("Loaded function 'MousePressed'");
                }
            }
            _ => {}
        }
        match lhk.get::<Function>("mousereleased") {
            Ok(func) => {
                lora_mousereleased = Some(func);
                if verbose {
                    vbosln("Loaded function 'MouseReleased'");
                }
            }
            _ => {}
        }
        match lhk.get::<Function>("mousemoved") {
            Ok(func) => {
                lora_mousemoved = Some(func);
                if verbose {
                    vbosln("Loaded function 'MouseMoved'");
                }
            }
            _ => {}
        }
        match lhk.get::<Function>("mousescrolled") {
            Ok(func) => {
                lora_mousescrolled = Some(func);
                if verbose {
                    vbosln("Loaded function 'MouseScrolled'");
                }
            }
            _ => {}
        }
        match lhk.get::<Function>("collision") {
            Ok(func) => {
                lora_collision = Some(func);
                if verbose {
                    vbosln("Loaded function 'Collision'");
                }
            }
            _ => {}
        }
        match lhk.get::<Function>("update") {
            Ok(func) => {
                lora_update = Some(func);
                if verbose {
                    vbosln("Loaded function 'Update'");
                }
            }
            _ => {}
        }
        match lhk.get::<Function>("render") {
            Ok(func) => {
                lora_render = Some(func);
                if verbose {
                    vbosln("Loaded function 'Render'");
                }
            }
            _ => {}
        }
        match lhk.get::<Function>("exit") {
            Ok(func) => {
                lora_exit = Some(func);
                if verbose {
                    vbosln("Loaded function 'Exit'");
                }
            }
            _ => {}
        }

        Self {
            _lua: lua,
            main_call,
            main_back,

            lora_load,
            lora_resized,
            lora_keypressed,
            lora_keyreleased,
            lora_mousepressed,
            lora_mousereleased,
            lora_mousemoved,
            lora_mousescrolled,
            lora_collision,
            lora_update,
            lora_render,
            lora_exit,
        }
    }

    pub fn begin(&mut self) {
        while let Ok(cmd) = self.main_call.recv() {
            match cmd {
                MainToLoraCall::Load => {
                    match &self.lora_load {
                        Some(func) => {
                            func.call::<()>(())
                                .expect("Calling function lora.load failed!");
                        }
                        _ => {}
                    }
                    self.main_back
                        .send(LoraToMainCall::Load)
                        .expect("Sending Load tx command failed!");
                }
                MainToLoraCall::Resized { x, y } => {
                    match &self.lora_resized {
                        Some(func) => {
                            func.call::<()>((x, y))
                                .expect("Calling function lora.resized failed!");
                        }
                        _ => {}
                    }
                    self.main_back
                        .send(LoraToMainCall::Resized)
                        .expect("Sending Resized tx command failed!");
                }
                MainToLoraCall::KeyPressed { code } => {
                    match &self.lora_keypressed {
                        Some(func) => {
                            func.call::<()>(code)
                                .expect("Calling function lora.keypressed failed!");
                        }
                        _ => {}
                    }
                    self.main_back
                        .send(LoraToMainCall::KeyPressed)
                        .expect("Sending KeyPressed tx command failed!");
                }
                MainToLoraCall::KeyReleased { code } => {
                    match &self.lora_keyreleased {
                        Some(func) => {
                            func.call::<()>(code)
                                .expect("Calling function lora.keyreleased failed!");
                        }
                        _ => {}
                    }
                    self.main_back
                        .send(LoraToMainCall::KeyReleased)
                        .expect("Sending KeyReleased tx command failed!");
                }
                MainToLoraCall::MousePressed { x, y, button } => {
                    match &self.lora_mousepressed {
                        Some(func) => {
                            func.call::<()>((x, y, button))
                                .expect("Calling function lora.mousepressed failed!");
                        }
                        _ => {}
                    }
                    self.main_back
                        .send(LoraToMainCall::MousePressed)
                        .expect("Sending MousePressed tx command failed!");
                }
                MainToLoraCall::MouseReleased { x, y, button } => {
                    match &self.lora_mousereleased {
                        Some(func) => {
                            func.call::<()>((x, y, button))
                                .expect("Calling function lora.mousereleased failed!");
                        }
                        _ => {}
                    }
                    self.main_back
                        .send(LoraToMainCall::MouseReleased)
                        .expect("Sending MouseReleased tx command failed!");
                }
                MainToLoraCall::MouseMoved { motion } => {
                    match &self.lora_mousemoved {
                        Some(func) => {
                            func.call::<()>((motion.0, motion.1))
                                .expect("Calling function lora.mousemoved failed!");
                        }
                        _ => {}
                    }
                    self.main_back
                        .send(LoraToMainCall::MouseMoved)
                        .expect("Sending MouseMoved tx command failed!");
                }
                MainToLoraCall::MouseScrolled { motion } => {
                    match &self.lora_mousescrolled {
                        Some(func) => {
                            func.call::<()>((motion.0, motion.1))
                                .expect("Calling function lora.mousescrolled failed!");
                        }
                        _ => {}
                    }
                    self.main_back
                        .send(LoraToMainCall::MouseScrolled)
                        .expect("Sending MouseScrolled tx command failed!");
                }
                MainToLoraCall::Collision { one, two } => {
                    match &self.lora_collision {
                        Some(func) => {
                            func.call::<()>((one, two))
                                .expect("Calling function lora.collision failed!");
                        }
                        _ => {}
                    }
                    self.main_back
                        .send(LoraToMainCall::Collision)
                        .expect("Sending Collision tx command failed!");
                }
                MainToLoraCall::Update { delta } => {
                    match &self.lora_update {
                        Some(func) => {
                            func.call::<()>(delta)
                                .expect("Calling function lora.update failed!");
                        }
                        _ => {}
                    }
                    self.main_back
                        .send(LoraToMainCall::Update)
                        .expect("Sending Update tx command failed!");
                }
                MainToLoraCall::Render => {
                    match &self.lora_render {
                        Some(func) => {
                            func.call::<()>(())
                                .expect("Calling function lora.render failed!");
                        }
                        _ => {}
                    }
                    self.main_back
                        .send(LoraToMainCall::Render)
                        .expect("Sending Render tx command failed!");
                }
                MainToLoraCall::Exit => {
                    match &self.lora_exit {
                        Some(func) => {
                            func.call::<()>(())
                                .expect("Calling function lora.exit failed!");
                        }
                        _ => {}
                    }
                    self.main_back
                        .send(LoraToMainCall::Exit)
                        .expect("Sending Exit tx command failed!");
                    break;
                }
            }
        }
    }
}
