PlayerJumped = false
PlayertwoJumped = false

PlayerIt = true

function lora.load()
    lora.set.physics.gravity(0, -1000)
    lora.set.physics.hertz(200)

    PlayerShape = lora.new.mesh({
        { 0.,   0.,   0., 0., 1., 0., 0., 1. },
        { -6.4, 25.6, 0., 0., 1., 0., 0., 1. },
        { 32,  0.,   0., 0., 1., 0., 0., 1. },
        { 16,   40,   0., 0., 1., 0., 0., 1. },
        { 38.4, 25.6, 0., 0., 1., 0., 0., 1. },
    }, { 0, 1, 2, 3, 4 })
    PlayerCollider = lora.new.collider(PlayerShape, "dynamic")
    PlayerSpawner = lora.new.spawner(PlayerShape, PlayerCollider)
    PlayerObject = PlayerSpawner:spawn(200, 100, 0)

    PlayertwoShape = lora.new.mesh({
        { 0.,   0.,   0., 0., 0., 1., 0., 1. },
        { -6.4, 25.6, 0., 0., 0., 1., 0., 1. },
        { 32,  0.,   0., 0., 0., 1., 0., 1. },
        { 16,   40,   0., 0., 0., 1., 0., 1. },
        { 38.4, 25.6, 0., 0., 0., 1., 0., 1. },
    }, { 0, 1, 2, 3, 4 })
    PlayertwoCollider = lora.new.collider(PlayertwoShape, "dynamic")
    PlayertwoSpawner = lora.new.spawner(PlayertwoShape, PlayertwoCollider)
    PlayertwoObject = PlayertwoSpawner:spawn((2000-200), 100, 0)

    MapBorder = lora.new.border({
        { 0,    0 },
        { 2000, 0 },
        { 2000, 1200 },
        { 0,    1200 },
        { 0,    0 },
    })

    TextOne = lora.new.text("Beans are scrumptious\nand inedible", { 100, 100 }, nil, 14, 0xFFFFFFFF, "both", "right")
    print(TextOne.bounds.x, TextOne.bounds.y, TextOne.bounds.w, TextOne.bounds.h)
end

function lora.resized(x, y)
    local scale = math.min(x / (2400), y / (1600))
    lora.set.camera.scale(scale, scale)

    lora.set.camera.position((2000/2)-((x/scale)/2), (1200/2)-((y/scale)/2))
end

function lora.keypressed(key)
    if key == "w" then
        if not PlayerJumped then
            PlayerObject:impulse(0, 1000000)
            PlayerJumped = true
        end
    end
    if key == "i" then
        if not PlayertwoJumped then
            PlayertwoObject:impulse(0, 1000000)
            PlayertwoJumped = true
        end
    end
    if key == "r" then
        PlayerObject.position.y = { x = 200, y = 100 }
        PlayerObject.motion = { x = 0, y = 0, r = 0 }
        PlayertwoObject.position = { x = 2360, y = 100 }
        PlayertwoObject.motion = { x = 0, y = 0, r = 0 }
        PlayerIt = true
    end
end

function lora.keyreleased(key)
    if key == "w" then
        PlayerJumped = false
    end
    if key == "i" then
        PlayertwoJumped = false
    end
end

function lora.collision(one, two)
    PlayerUUID = PlayerObject.id
    PlayertwoUUID = PlayertwoObject.id

    if one == PlayerUUID or one == PlayertwoUUID then
        if two == PlayerUUID or two == PlayertwoUUID then
            PlayerIt = not PlayerIt
        end
    end
end

function lora.update(delta)
    if lora.get.key.state("a") then
        PlayerObject:torque(100000000)
    end
    if lora.get.key.state("d") then
        PlayerObject:torque(-100000000)

    end

    if lora.get.key.state("j") then
        PlayertwoObject:torque(100000000)
    end
    if lora.get.key.state("l") then
        PlayertwoObject:torque(-100000000)
    end
end

function lora.render()
    local drawpos;
    if PlayerIt then
        drawpos = PlayerObject.position
    else
        drawpos = PlayertwoObject.position
    end

    lora.draw.circle(drawpos.x, (drawpos.y + 50), 10, { 1, 1, 1, 1 })

    lora.draw.line(0, 0, 2000, 0, 100, {0, 0, 1, 1})
    lora.draw.line(2000, 0, 2000, 1200, 100, {0, 0, 1, 1})
    lora.draw.line(2000, 1200, 0, 1200, 100, {0, 0, 1, 1})
    lora.draw.line(0, 1200, 0, 0, 100, {0, 0, 1, 1})
end
