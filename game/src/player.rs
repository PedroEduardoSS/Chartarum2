use raylib::prelude::*;

pub const SPRITE_SCALE: f32 = 0.30;

pub struct Player {
    pub pos: Vector2,
    pub facing: usize,
    pub moving: bool,
    pub anim_time: f32,
    pub sprites: Vec<Texture2D>,
    pub has_sprites: bool,
}

impl Player {
    pub fn new(rl: &mut RaylibHandle, thread: &RaylibThread) -> Player {
        let dirs = ["frente", "costas", "esquerda", "direita"];
        let bases = [
            "assets/sprites_personagem",
            "../game/assets/sprites_personagem",
            "../assets/sprites_personagem",
        ];

        let mut sprites: Vec<Texture2D> = Vec::new();
        let mut complete = true;

        'outer: for dir in dirs.iter() {
            for frame in 1..=4 {
                let mut found = None;
                for base in bases.iter() {
                    let path = format!("{}/{}_{:02}.png", base, dir, frame);
                    if let Ok(t) = rl.load_texture(thread, &path) {
                        t.set_texture_filter(thread, TextureFilter::TEXTURE_FILTER_POINT);
                        found = Some(t);
                        break;
                    }
                }
                match found {
                    Some(t) => sprites.push(t),
                    None => {
                        complete = false;
                        break 'outer;
                    }
                }
            }
        }

        if !complete {
            sprites.clear();
        }
        let has_sprites = complete && sprites.len() == 16;

        Player {
            pos: Vector2::new(1200.0, 1180.0),
            facing: 0,
            moving: false,
            anim_time: 0.0,
            sprites,
            has_sprites,
        }
    }

    pub fn frame(&self) -> usize {
        ((self.anim_time * 8.0) as usize) % 4
    }

    pub fn texture(&self) -> Option<&Texture2D> {
        if !self.has_sprites {
            return None;
        }
        self.sprites.get(self.facing * 4 + self.frame())
    }

    pub fn footprint(&self) -> Rectangle {
        Rectangle::new(self.pos.x - 16.0, self.pos.y - 18.0, 32.0, 22.0)
    }

    pub fn update(
        &mut self,
        rl: &RaylibHandle,
        dt: f32,
        obstacles: &[Rectangle],
        width: f32,
        height: f32,
    ) {
        let mut dx = 0.0f32;
        let mut dy = 0.0f32;

        if rl.is_key_down(KeyboardKey::KEY_A) || rl.is_key_down(KeyboardKey::KEY_LEFT) {
            dx -= 1.0;
        }
        if rl.is_key_down(KeyboardKey::KEY_D) || rl.is_key_down(KeyboardKey::KEY_RIGHT) {
            dx += 1.0;
        }
        if rl.is_key_down(KeyboardKey::KEY_W) || rl.is_key_down(KeyboardKey::KEY_UP) {
            dy -= 1.0;
        }
        if rl.is_key_down(KeyboardKey::KEY_S) || rl.is_key_down(KeyboardKey::KEY_DOWN) {
            dy += 1.0;
        }

        self.moving = dx != 0.0 || dy != 0.0;

        if self.moving {
            let len = (dx * dx + dy * dy).sqrt();
            dx /= len;
            dy /= len;

            if dx.abs() > dy.abs() {
                self.facing = if dx > 0.0 { 3 } else { 2 };
            } else {
                self.facing = if dy > 0.0 { 0 } else { 1 };
            }

            let step = 240.0 * dt;
            let mut moved = false;

            let nx = self.pos.x + dx * step;
            if !self.blocked(nx, self.pos.y, obstacles) {
                self.pos.x = nx;
                moved = true;
            }

            let ny = self.pos.y + dy * step;
            if !self.blocked(self.pos.x, ny, obstacles) {
                self.pos.y = ny;
                moved = true;
            }

            self.pos.x = self.pos.x.clamp(20.0, width - 20.0);
            self.pos.y = self.pos.y.clamp(28.0, height - 8.0);

            if moved {
                self.anim_time += dt;
            } else {
                self.moving = false;
                self.anim_time = 0.0;
            }
        } else {
            self.anim_time = 0.0;
        }
    }

    fn blocked(&self, x: f32, y: f32, obstacles: &[Rectangle]) -> bool {
        let r = Rectangle::new(x - 16.0, y - 18.0, 32.0, 22.0);
        obstacles.iter().any(|o| rects_overlap(&r, o))
    }
}

fn rects_overlap(a: &Rectangle, b: &Rectangle) -> bool {
    a.x < b.x + b.width && a.x + a.width > b.x && a.y < b.y + b.height && a.y + a.height > b.y
}
