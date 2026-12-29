# lora

LORA is a Lua framework that uses Rust's wgpu and winit libraries under the hood, meaning it is extremely fast and capable. At the same time, much of the hard programming is abstracted away into simple Lua functions such as `lora.set.window.size(..)` or `lora.new.object(..)`. Additionally, Rust's rapier2d library is used to handle physics, which has much better performance in complicated scenarios than box2d!

Soon enough there will be a [web url](lora.ched.red) that will hold the docs and more information about the project! For now, however, it is not up, and I'm not quite ready to publish this project.

## Functions

Functions with '=' or '-' are implemented, with '-' meaning untested.

```
[=] lora.set.window.title(text: string) -> nil
[=] lora.set.window.size(w: int, h: int) -> nil
[=] lora.set.window.resizable(is: bool) -> nil
[=] lora.set.physics.gravity(x: number, y: number) -> nil
[=] lora.set.physics.hertz(hz: number) -> nil
[=] lora.set.camera.position(x: number, y: number) -> nil
[=] lora.set.camera.scale(w: number, h: number) -> nil

[=] lora.get.window.size() -> table[w: int, h: int]
[=] lora.get.key.state(key: string) -> bool
[=] lora.get.mouse.position() -> table[x: number, y: number]
[=] lora.get.camera.position() -> table[x: number, y: number]
[ ] lora.get.camera.scale() -> table[w: number, h: number]

[=] lora.new.border(points: [number[]]) -> lora.Border
[|] lora.new.image(image: string, scale: number) -> lora.Image
[|] lora.new.shape(type: string("box"|"ball"|"capsule"), w: number, h: number, color: number[]) -> lora.Shape
[|] lora.new.hull(vertices: [number[]], indices: int[] | nil) -> lora.Shape
[|] lora.new.mesh(vertices: [number[]], indices: [int[]] | nil) -> lora.Shape
[|] lora.new.collider(shape: lora.Shape, collision: string("static"|"diaxial"|"dynamic")) -> lora.Collider
[=] lora.new.spawner(shape: lora.Shape | nil, collider: lora.Collider | nil) -> lora.Spawner
[=] lora.new.sound(sound: string) -> lora.Sound
[-] lora.new.text(text: string, position: table[x: number, y: number], bounds: table[up: number, down: number, left: number, right: number] | nil, size: f32, color: u32, wrap: "word"|"char"|"both" | nil, align: "left"|"center"|"right"|"justified"|"end" | nil) -> lora.Text
lora.new.network.client()

[|] lora.draw.line(x1: number, y1: number, x2: number, y2: number, color: number[]) -> nil
[=] lora.draw.circle(x: number, y: number, radius: number, color: number[]) -> nil
[=] lora.draw.rect(x: number, y: number, w: number, h: number, r: number, color: number[]) -> nil

[=] lora.Sound.id -> number
[=] lora.Sound.play(volume: number, pitch: number) -> nil
[ ] lora.Sound.loop(count: number) -> nil
[ ] lora.Sound.fade(time: number, volume: number, pitch: number) -> nil
[ ] lora.Sound.stop() -> nil

[-] lora.Text.id -> number
[ ] lora.Text.data <-> string
[ ] lora.Text.position <-> table[x: number, y: number]
[-] lora.Text.bounds <-> table[up: number, down: number, left: number, right: number]
[ ] lora.Text.size <-> number
[ ] lora.Text.color <-> number
[ ] lora.Text.wrap <-> "word"|"char"|"both" | nil


[=] lora.Border.id -> number
[=] lora.Border.position <-> table[x: number, y: number]
[=] lora.Border.angle <-> number
[=] lora.Border.enable() -> nil
[=] lora.Border.disable() -> nil
[=] lora.Border.toggle() -> nil

[=] lora.Shape.id -> number

[=] lora.Collider.id -> number

[=] lora.Spawner.id -> number
[=] lora.Spawner.spawn(x, y, r) -> lora.Object

[=] lora.Object.id -> number
[=] lora.Object.world <-> table[x: number, y: number] // real pos
[=] lora.Object.position <-> table[x: number, y: number] // centered pos
[=] lora.Object.motion <-> table[x: number, y: number, r: number]
[=] lora.Object.angle <-> number
[=] lora.Object.impulse(x: number, y: number) -> nil
[=] lora.Object.force(x: number, y: number) -> nil
[=] lora.Object.shove(x1: number, y1: number, x2: number, y2: number) -> nil
[=] lora.Object.torque(r: number) -> nil
[ ] lora.Object.show() -> nil
[ ] lora.Object.hide() -> nil
[=] lora.Object.enable() -> nil
[=] lora.Object.disable() -> nil
[=] lora.Object.toggle() -> nil

lora.Network.client() -> ?
```

```
[=] lora.load() -> nil
[=] lora.keypressed(key: string) -> nil
[=] lora.keyreleased(key: string) -> nil
[=] lora.mousepressed(x: number, y: number, button: number) -> nil
[=] lora.mousereleased(x: number, y: number, button: number) -> nil
[=] lora.mousemoved(x: number, y: number) -> nil
[=] lora.mousescrolled(x: number, y: number) -> nil
[=] lora.collision(one: number, two: number) -> nil
[=] lora.resized(x: number, y: number) -> nil
[=] lora.update() -> nil
[=] lora.render() -> nil
[=] lora.exit() -> nil
```

```
[=] Text
[=] Shape
[=] Sound
[=] Spawner
[=] Border
[=] Object
[=] Collider
 Network
```

```
TODO:

- Organize TODO section
0. Use colliders
1. Fix text
2. Image -> Image and Sprite separately


- Verify traits (Clone, Copy, etc.)
- Enforce at least one physics tick before rendering, unless lora.update is not present
- Add the rest of the functions ([=] and [-] means fully implemented, but [-] is untested/able)
- Add safeguard to prevent pushing static objects, or objects without colliders (or at least warning)
- Create descriptions for functions in lora_meta.lua
- Add output dir param for compiler
- Make density, friction, air drag, etc. accessible via Lua

- Replace 200 instances/everything with a reasonable number
- Handle exceptions for when lora.update and/or lora.render is not present
- Make github workflow work
- Collider layers

- Refactor
- Fix compiler

- Either return number, number or { number, number }

- Compiler
- Make things optional
- Make compiled .lora and window id use name from lora.json
- Read from common filepaths
- Make sure paths are always relative to parent/cwd
- Add Sprite to be connected to Shape, make the Image creator just load the image
  - load image
  - Sprite uses image (slice)
  - Make image immediately renderable

- Make filer search platform-specific locations for .lora when filepath is not provided
- Make sure to Render only if any primitive drawing function is called
- Make sure to update and render objects if objects EXIST
- Texture data with Mesh? Or stuff with Sprite
- Make interpolation of Primitives interpolate Alpha, not entire color
- Make lora functions error/fail on incorrect inputs

- Figure out native apps
  - Make lora use env variable LORA_FILEPATH?

- FUTURE:
  - Advanced functions/capabilities via wgpu::ExperimentalFeatures::enabled()
    - Custom shaders?
  - Move to fields over functions
    - GETs are fields
    - SETs are functions
    - remove world_center and make position return it
  - wasm32-unknown-unknown support
    - Only runs .lora files

- BUGS:
  - accessing stray/nonexistent shapes causes physics with borders to stop
```

```
Compiler will:
- Compile all files into a .lora
- Create package based on platform
  - Windows: bundle lora.exe and game.id.lora into "Game Name".exe
  - MacOS: "Game Name".app
  \- Contents
     |- MacOS
     |  \- lora (unix)
     |- Resources
     |  \- game.id.lora
     |- Info.plist


Lora will handle searching compiled filepaths like this:
- Read length of code
- Skip length of code
/ - Check length for filepath N
| - Read filepath N
| - If filepath N matches, read length of bytes and copy M bytes of file N
| - If not, skip M bytes
\ - All else fails, error (file not found 'filepath')
```
