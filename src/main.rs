use raylib::prelude::*;

const HORIZONTAL_VELOCITY: f32 = 200.0;
const GRAVITY: f32 = 900.0;
const JUMP_VELOCITY: f32 = -300.0;
const FRICTION: f32 = 500.0;

// ------- Components
struct Physics {
    position: Rectangle,
    velocity: Vector2,
}

struct Sprite {
    texture: Texture2D,
}

struct KeyboardControl;

// ------- World
struct World {
    // Indeks w Vec to Entity ID
    physics: Vec<Option<Physics>>,
    sprites: Vec<Option<Sprite>>,
    controls: Vec<Option<KeyboardControl>>,
}

impl World {
    fn new() -> Self {
        Self {
            physics: Vec::new(),
            sprites: Vec::new(),
            controls: Vec::new(),
        }
    }

    fn spawn_player(&mut self, phys: Physics, sprite: Sprite) {
        self.physics.push(Some(phys));
        self.sprites.push(Some(sprite));
        self.controls.push(Some(KeyboardControl));
    }

    fn spawn_empty(&mut self) -> usize {
        let i = self.physics.len();
        self.physics.push(None);
        self.sprites.push(None);
        self.controls.push(None);
        i
    }
}

// --------------- SYSTEMS
fn system_input(world: &mut World, rl: &RaylibHandle) {
    // Szukamy encji, które mają fizykę ORAZ sterowanie
    for (phys, control) in world.physics.iter_mut().zip(world.controls.iter()) {
        if let (Some(p), Some(_)) = (phys, control) {
            if rl.is_key_down(KeyboardKey::KEY_SIX) {
                p.velocity.x = HORIZONTAL_VELOCITY;
            } else if rl.is_key_down(KeyboardKey::KEY_FOUR) {
                p.velocity.x = -HORIZONTAL_VELOCITY;
            } else {
                p.velocity.x = 0.0;
            }
            if rl.is_key_pressed(KeyboardKey::KEY_EIGHT) {
                p.velocity.y = JUMP_VELOCITY;
            }
        }
    }
}

fn system_render(world: &World, raylib: &mut RaylibDrawHandle) {
    raylib.clear_background(Color::SKYBLUE);
    for (sprite, physics) in world.sprites.iter().zip(world.physics.iter()) {
        if let (Some(s), Some(p)) = (sprite, physics) {
            raylib.draw_texture_pro(
                &s.texture,
                Rectangle::new(0.0, 0.0, p.position.width, p.position.height),
                p.position,
                Vector2::new(0.0, 0.0),
                0.0,
                Color::RAYWHITE,
            );
        }
    }
}

fn system_physics(world: &mut World, dt: f32, screen_height: f32) {
    for phys in world.physics.iter_mut().flatten() {
        phys.velocity.y += 900.0 * dt; // grawitacja
        phys.position.x += phys.velocity.x * dt;
        phys.position.y += phys.velocity.y * dt;
        if (phys.position.y + phys.position.height) > screen_height {
            phys.position.y = screen_height - phys.position.height;
            phys.velocity.y = 0.0;
        }
    }
}

fn main() {
    let (mut rl, thread) = raylib::init().size(640, 480).title("Hello, World").build();
    let mut world = World::new();
    let player = world.spawn_empty();
    world.physics[player] = Some(Physics {
        position: Rectangle::new(100.0, 100.0, 128.0, 128.0),
        velocity: Vector2::default(),
    });
    world.sprites[player] = Some(Sprite {
        texture: rl
            .load_texture(&thread, "assets/mage.png")
            .expect("Failed to load texture. Make sure 'assets/mage.png' exists."),
    });
    world.controls[player] = Some(KeyboardControl {});

    rl.set_target_fps(120);
    while !rl.window_should_close() {
        system_input(&mut world, &rl);
        system_physics(&mut world, rl.get_frame_time(), rl.get_screen_height() as f32);

        let mut d = rl.begin_drawing(&thread);
        //        rl.draw(&thread, |mut d| {
        system_render(&world, &mut d);
        d.draw_text("Hello, world!", 12, 12, 20, Color::BLACK);
        //        });
    }
}
