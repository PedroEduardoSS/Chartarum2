mod card_game;
mod npc;
mod player;
mod world;

use card_game::{CardGame, Input as CardInput, Outcome};
use npc::{Npc, NpcMotion, NpcSprite, load_sprites, make_motion, make_npcs};
use player::Player;
use raylib::prelude::*;
use std::time::{SystemTime, UNIX_EPOCH};
use world::{Interior, Village, build_interiors, build_village};

const SCREEN_W: i32 = 1280;
const SCREEN_H: i32 = 720;

enum Mode {
    World,
    Dialog(DialogState),
    Cards(CardGame),
}

struct DialogState {
    npc: usize,
    choice: usize,
}

struct Message {
    text: String,
    timer: f32,
}

struct Game {
    player: Player,
    village: Village,
    interiors: Vec<Interior>,
    npcs: Vec<Npc>,
    npc_motion: Vec<NpcMotion>,
    npc_sprites: Vec<Option<NpcSprite>>,
    location: Option<usize>,
    return_pos: Vector2,
    mode: Mode,
    camera: Vector2,
    mouse: Vector2,
    near_npc: Option<usize>,
    near_door: Option<usize>,
    near_exit: bool,
    message: Option<Message>,
    time: f32,
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(1280, 720)
        .title("Chartarum - A Vila")
        .build();
    rl.set_target_fps(60);

    let mut game = Game::new(&mut rl, &thread);

    while !rl.window_should_close() {
        let dt = rl.get_frame_time().min(0.05);
        game.update(&rl, dt);

        let mut d = rl.begin_drawing(&thread);
        game.draw(&mut d);
    }
}

impl Game {
    fn new(rl: &mut RaylibHandle, thread: &RaylibThread) -> Game {
        let village = build_village();
        let interiors = build_interiors(&village);
        let npcs = make_npcs();
        let npc_motion = make_motion(&npcs);
        let npc_sprites = load_sprites(rl, thread, &npcs);
        let player = Player::new(rl, thread);

        let spawn = Vector2::new(1200.0, 1180.0);

        Game {
            player,
            village,
            interiors,
            npcs,
            npc_motion,
            npc_sprites,
            location: None,
            return_pos: spawn,
            mode: Mode::World,
            camera: spawn,
            mouse: Vector2::new(0.0, 0.0),
            near_npc: None,
            near_door: None,
            near_exit: false,
            message: Some(Message {
                text: "Bem-vindo a vila de Chartarum. Procure os NPCs e as portas.".to_string(),
                timer: 5.0,
            }),
            time: 0.0,
        }
    }

    fn set_message(&mut self, text: &str) {
        self.message = Some(Message {
            text: text.to_string(),
            timer: 4.0,
        });
    }

    fn update(&mut self, rl: &RaylibHandle, dt: f32) {
        self.time += dt;
        self.mouse = rl.get_mouse_position();

        if let Some(m) = &mut self.message {
            m.timer -= dt;
        }
        if self.message.as_ref().map_or(false, |m| m.timer <= 0.0) {
            self.message = None;
        }

        if matches!(&self.mode, Mode::World) {
            self.update_world(rl, dt);
        } else if matches!(&self.mode, Mode::Dialog(_)) {
            self.update_dialog(rl);
        } else {
            self.update_cards(rl, dt);
        }
    }

    fn update_world(&mut self, rl: &RaylibHandle, dt: f32) {
        let (bw, bh) = match self.location {
            None => (self.village.width, self.village.height),
            Some(i) => (self.interiors[i].width, self.interiors[i].height),
        };

        {
            let obstacles: &[Rectangle] = match self.location {
                None => &self.village.obstacles,
                Some(i) => &self.interiors[i].obstacles,
            };
            self.player.update(rl, dt, obstacles, bw, bh);
        }

        self.update_camera(dt);
        self.update_npcs(dt);

        self.near_npc = self.find_npc();
        self.near_door = if self.location.is_none() {
            self.find_door()
        } else {
            None
        };
        self.near_exit = self.is_near_exit();

        if rl.is_key_pressed(KeyboardKey::KEY_E) {
            if let Some(i) = self.near_npc {
                self.mode = Mode::Dialog(DialogState { npc: i, choice: 0 });
                return;
            }
            if self.location.is_some() && self.near_exit {
                self.exit_building();
                return;
            }
            if let Some(i) = self.near_door {
                self.enter_building(i);
                return;
            }
            self.set_message("Nada por aqui. Procure NPCs e portas com o selo dourado.");
        }
    }

    fn update_npcs(&mut self, dt: f32) {
        let (bw, bh) = match self.location {
            None => (self.village.width, self.village.height),
            Some(i) => (self.interiors[i].width, self.interiors[i].height),
        };
        let obstacles: &[Rectangle] = match self.location {
            None => &self.village.obstacles,
            Some(i) => &self.interiors[i].obstacles,
        };
        npc::update_motion(
            &mut self.npcs,
            &mut self.npc_motion,
            self.location,
            self.time,
            dt,
            obstacles,
            bw,
            bh,
        );
    }

    fn update_dialog(&mut self, rl: &RaylibHandle) {
        let (npc_idx, mut choice) = match &self.mode {
            Mode::Dialog(d) => (d.npc, d.choice),
            _ => return,
        };

        let mouse = rl.get_mouse_position();
        let click = rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT);
        let play_rect = dialog_play_rect();
        let close_rect = dialog_close_rect();

        if point_in_rect(play_rect, mouse) {
            choice = 0;
        }
        if point_in_rect(close_rect, mouse) {
            choice = 1;
        }

        if rl.is_key_pressed(KeyboardKey::KEY_UP) || rl.is_key_pressed(KeyboardKey::KEY_W) {
            choice = 0;
        }
        if rl.is_key_pressed(KeyboardKey::KEY_DOWN) || rl.is_key_pressed(KeyboardKey::KEY_S) {
            choice = 1;
        }

        let mut start = false;
        let mut close = false;

        if click {
            if point_in_rect(play_rect, mouse) {
                start = true;
            }
            if point_in_rect(close_rect, mouse) {
                close = true;
            }
        }

        let confirm =
            rl.is_key_pressed(KeyboardKey::KEY_E) || rl.is_key_pressed(KeyboardKey::KEY_ENTER);
        if confirm {
            if choice == 0 {
                start = true;
            } else {
                close = true;
            }
        }
        if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
            close = true;
        }

        if start {
            let name = self.npcs[npc_idx].name;
            let seed = random_seed().wrapping_add(npc_idx as u64 * 7919);
            self.mode = Mode::Cards(CardGame::new(name, seed));
            self.message = None;
            return;
        }
        if close {
            self.mode = Mode::World;
            return;
        }

        if let Mode::Dialog(d) = &mut self.mode {
            d.choice = choice;
        }
    }

    fn update_cards(&mut self, rl: &RaylibHandle, dt: f32) {
        let number = if rl.is_key_pressed(KeyboardKey::KEY_ONE) {
            Some(0)
        } else if rl.is_key_pressed(KeyboardKey::KEY_TWO) {
            Some(1)
        } else if rl.is_key_pressed(KeyboardKey::KEY_THREE) {
            Some(2)
        } else if rl.is_key_pressed(KeyboardKey::KEY_FOUR) {
            Some(3)
        } else if rl.is_key_pressed(KeyboardKey::KEY_FIVE) {
            Some(4)
        } else if rl.is_key_pressed(KeyboardKey::KEY_SIX) {
            Some(5)
        } else if rl.is_key_pressed(KeyboardKey::KEY_SEVEN) {
            Some(6)
        } else {
            None
        };

        let row_key = if rl.is_key_pressed(KeyboardKey::KEY_Q) {
            Some(0)
        } else if rl.is_key_pressed(KeyboardKey::KEY_A) {
            Some(1)
        } else {
            None
        };

        let input = CardInput {
            mouse: rl.get_mouse_position(),
            click: rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT),
            esc: rl.is_key_pressed(KeyboardKey::KEY_ESCAPE),
            pass: rl.is_key_pressed(KeyboardKey::KEY_P),
            number,
            row_key,
        };

        let outcome = if let Mode::Cards(cg) = &mut self.mode {
            cg.update(&input, dt)
        } else {
            None
        };

        if let Some(o) = outcome {
            self.mode = Mode::World;
            self.set_message(outcome_text(o));
        }
    }

    fn enter_building(&mut self, i: usize) {
        self.return_pos = self.player.pos;
        self.location = Some(i);
        self.player.pos = self.interiors[i].spawn;
        self.player.facing = 1;
        self.player.anim_time = 0.0;
        self.camera = Vector2::new(
            self.interiors[i].width / 2.0,
            self.interiors[i].height / 2.0,
        );
        let name = self.interiors[i].name.clone();
        self.set_message(&format!("Voce entrou em {}.", name));
    }

    fn exit_building(&mut self) {
        self.location = None;
        self.player.pos = self.return_pos;
        self.player.facing = 0;
        self.player.anim_time = 0.0;
        self.camera = self.player.pos;
        self.near_exit = false;
        self.set_message("Voce voltou para a vila.");
    }

    fn find_npc(&self) -> Option<usize> {
        let mut best = None;
        let mut best_d = 96.0f32 * 96.0;
        for (i, n) in self.npcs.iter().enumerate() {
            if n.location != self.location {
                continue;
            }
            let dx = n.pos.x - self.player.pos.x;
            let dy = n.pos.y - self.player.pos.y;
            let d = dx * dx + dy * dy;
            if d < best_d {
                best_d = d;
                best = Some(i);
            }
        }
        best
    }

    fn find_door(&self) -> Option<usize> {
        if self.location.is_some() {
            return None;
        }
        let f = self.player.footprint();
        self.village
            .buildings
            .iter()
            .position(|b| rects_overlap(&f, &b.door))
    }

    fn is_near_exit(&self) -> bool {
        let i = match self.location {
            Some(i) => i,
            None => return false,
        };
        rects_overlap(&self.player.footprint(), &self.interiors[i].exit)
    }

    fn update_camera(&mut self, dt: f32) {
        let target = match self.location {
            None => {
                let half = Vector2::new(SCREEN_W as f32 / 2.0, SCREEN_H as f32 / 2.0);
                let w = self.village.width;
                let h = self.village.height;
                let tx = if w > SCREEN_W as f32 {
                    self.player.pos.x.clamp(half.x, w - half.x)
                } else {
                    w * 0.5
                };
                let ty = if h > SCREEN_H as f32 {
                    self.player.pos.y.clamp(half.y, h - half.y)
                } else {
                    h * 0.5
                };
                Vector2::new(tx, ty)
            }
            Some(i) => Vector2::new(
                self.interiors[i].width / 2.0,
                self.interiors[i].height / 2.0,
            ),
        };

        if self.location.is_some() {
            self.camera = target;
            return;
        }

        let t = (dt * 7.0).min(1.0);
        self.camera.x += (target.x - self.camera.x) * t;
        self.camera.y += (target.y - self.camera.y) * t;
    }

    fn draw(&self, d: &mut impl RaylibDraw) {
        match &self.mode {
            Mode::World => self.draw_world(d),
            Mode::Dialog(dlg) => {
                self.draw_world(d);
                self.draw_dialog(d, dlg);
            }
            Mode::Cards(cg) => cg.draw(d, self.mouse),
        }
    }

    fn draw_world(&self, d: &mut impl RaylibDraw) {
        match self.location {
            None => self.draw_village(d),
            Some(i) => self.draw_interior(d, i),
        }
        self.draw_hud(d);
    }

    fn draw_village(&self, d: &mut impl RaylibDraw) {
        let cam = self.camera;
        d.draw_rectangle(0, 0, SCREEN_W, SCREEN_H, rgb(62, 112, 60));

        for i in 0..600u32 {
            let x = hash01(i, 11) * self.village.width;
            let y = hash01(i, 23) * self.village.height;
            let sp = to_screen(Vector2::new(x, y), cam);
            if sp.x > -10.0
                && sp.x < SCREEN_W as f32 + 10.0
                && sp.y > -10.0
                && sp.y < SCREEN_H as f32 + 10.0
            {
                let color = if i % 7 == 0 {
                    rgb(92, 150, 80)
                } else {
                    rgb(50, 96, 52)
                };
                d.draw_rectangle(sp.x as i32, sp.y as i32, 2, 6, color);
            }
        }

        let roads = [
            Rectangle::new(0.0, 980.0, 2400.0, 120.0),
            Rectangle::new(1160.0, 0.0, 120.0, 1800.0),
        ];
        for r in roads {
            draw_world_rect(d, cam, r, rgb(166, 138, 92));
        }

        for b in &self.village.buildings {
            let path = Rectangle::new(b.door.x - 14.0, b.door.y - 6.0, b.door.width + 28.0, 96.0);
            draw_world_rect(d, cam, path, rgb(158, 132, 90));
        }

        let pc = to_screen(Vector2::new(1200.0, 900.0), cam);
        d.draw_circle(pc.x as i32, pc.y as i32, 300.0, rgb(150, 140, 120));
        d.draw_circle(pc.x as i32, pc.y as i32, 285.0, rgb(168, 158, 136));
        d.draw_circle(pc.x as i32, pc.y as i32, 160.0, rgb(150, 140, 120));
        for i in 0..8 {
            let a = i as f32 * 0.785398;
            d.draw_line(
                pc.x as i32,
                pc.y as i32,
                (pc.x + a.cos() * 280.0) as i32,
                (pc.y + a.sin() * 280.0) as i32,
                Color::new(110, 102, 90, 90),
            );
        }

        for (i, b) in self.village.buildings.iter().enumerate() {
            draw_building(d, cam, b, self.near_door == Some(i));
        }

        let fc = to_screen(Vector2::new(1200.0, 900.0), cam);
        d.draw_circle(fc.x as i32, fc.y as i32, 74.0, rgb(90, 90, 84));
        d.draw_circle(fc.x as i32, fc.y as i32, 64.0, rgb(60, 110, 150));
        d.draw_circle(fc.x as i32, fc.y as i32, 52.0, rgb(80, 150, 190));
        d.draw_circle(fc.x as i32, fc.y as i32, 14.0, rgb(190, 200, 190));
        d.draw_circle(fc.x as i32 - 20, fc.y as i32 - 10, 4.0, rgb(210, 238, 250));

        for (p, radius) in &self.village.trees {
            let sp = to_screen(*p, cam);
            d.draw_circle(
                sp.x as i32 + 4,
                sp.y as i32 + 6,
                *radius,
                Color::new(0, 0, 0, 60),
            );
            d.draw_rectangle(sp.x as i32 - 8, sp.y as i32 - 18, 16, 34, rgb(78, 54, 34));
            d.draw_circle(sp.x as i32, sp.y as i32 - 48, *radius, rgb(38, 84, 44));
            d.draw_circle(
                sp.x as i32 - 12,
                sp.y as i32 - 58,
                *radius * 0.66,
                rgb(52, 104, 52),
            );
            d.draw_circle(
                sp.x as i32 + 16,
                sp.y as i32 - 52,
                *radius * 0.58,
                rgb(46, 96, 48),
            );
        }

        let lamps = [
            (1110.0, 700.0),
            (1300.0, 700.0),
            (1110.0, 1100.0),
            (1300.0, 1100.0),
            (600.0, 980.0),
            (1800.0, 980.0),
        ];
        for (lx, ly) in lamps {
            let sp = to_screen(Vector2::new(lx, ly), cam);
            d.draw_circle(
                sp.x as i32,
                sp.y as i32 - 34,
                26.0,
                Color::new(255, 210, 100, 38),
            );
            d.draw_rectangle(sp.x as i32 - 3, sp.y as i32 - 34, 6, 40, rgb(40, 36, 30));
            d.draw_circle(sp.x as i32, sp.y as i32 - 40, 7.0, rgb(255, 215, 110));
        }

        self.draw_characters(d, cam);
    }

    fn draw_interior(&self, d: &mut impl RaylibDraw, idx: usize) {
        let room = &self.interiors[idx];
        let cam = self.camera;

        d.draw_rectangle(0, 0, SCREEN_W, SCREEN_H, rgb(8, 8, 10));

        let origin = to_screen(Vector2::new(0.0, 0.0), cam);
        let ox = origin.x as i32;
        let oy = origin.y as i32;
        let w = room.width as i32;
        let h = room.height as i32;

        d.draw_rectangle(ox, oy, w, h, room.floor);

        let mut x = ox + 26;
        while x < ox + w {
            d.draw_line(x, oy, x, oy + h, Color::new(0, 0, 0, 22));
            x += 52;
        }

        d.draw_rectangle(ox + 330, oy + 250, 240, 150, room.rug);
        d.draw_rectangle_lines(ox + 330, oy + 250, 240, 150, Color::new(230, 200, 150, 90));

        d.draw_rectangle(ox, oy, w, 28, room.wall);
        d.draw_rectangle(ox, oy, 28, h, room.wall);
        d.draw_rectangle(ox + w - 28, oy, 28, h, room.wall);
        d.draw_rectangle(ox, oy + h - 28, 370, 28, room.wall);
        d.draw_rectangle(ox + 530, oy + h - 28, w - 530, 28, room.wall);
        d.draw_line(ox, oy + 28, ox + w, oy + 28, Color::new(0, 0, 0, 80));

        for (r, color) in &room.furniture {
            let p = to_screen(Vector2::new(r.x, r.y), cam);
            d.draw_rectangle(
                p.x as i32 + 4,
                p.y as i32 + 5,
                r.width as i32,
                r.height as i32,
                Color::new(0, 0, 0, 60),
            );
            d.draw_rectangle(
                p.x as i32,
                p.y as i32,
                r.width as i32,
                r.height as i32,
                *color,
            );
            d.draw_rectangle(
                p.x as i32,
                p.y as i32,
                r.width as i32,
                6,
                Color::new(255, 255, 255, 25),
            );
            d.draw_rectangle_lines(
                p.x as i32,
                p.y as i32,
                r.width as i32,
                r.height as i32,
                Color::new(30, 24, 18, 255),
            );
        }

        let dp = to_screen(Vector2::new(room.exit.x, room.exit.y), cam);
        let exit_color = if self.near_exit {
            rgb(110, 80, 40)
        } else {
            rgb(70, 52, 32)
        };
        d.draw_rectangle(
            dp.x as i32,
            dp.y as i32,
            room.exit.width as i32,
            room.exit.height as i32,
            exit_color,
        );
        d.draw_rectangle_lines(
            dp.x as i32,
            dp.y as i32,
            room.exit.width as i32,
            room.exit.height as i32,
            if self.near_exit {
                rgb(255, 206, 84)
            } else {
                rgb(40, 30, 20)
            },
        );
        d.draw_text(
            "SAIDA",
            dp.x as i32 + 48,
            dp.y as i32 + 24,
            18,
            rgb(240, 220, 170),
        );

        for (lx, ly) in [
            (200.0, 120.0),
            (700.0, 120.0),
            (200.0, 500.0),
            (700.0, 500.0),
        ] {
            let p = to_screen(Vector2::new(lx, ly), cam);
            d.draw_circle(p.x as i32, p.y as i32, 42.0, Color::new(255, 210, 120, 16));
            d.draw_circle(p.x as i32, p.y as i32, 8.0, rgb(255, 214, 120));
        }

        draw_text_c(d, &room.name, SCREEN_W / 2, oy + 3, 18, rgb(240, 225, 190));

        self.draw_characters(d, cam);
    }

    fn draw_characters(&self, d: &mut impl RaylibDraw, cam: Vector2) {
        let mut local: Vec<(usize, &Npc)> = self
            .npcs
            .iter()
            .enumerate()
            .filter(|(_, n)| n.location == self.location)
            .collect();
        local.sort_by(|a, b| {
            a.1.pos
                .y
                .partial_cmp(&b.1.pos.y)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let mut player_drawn = false;
        for (idx, n) in local {
            if !player_drawn && n.pos.y > self.player.pos.y {
                let pp = to_screen(self.player.pos, cam);
                self.draw_player(d, pp.x, pp.y);
                player_drawn = true;
            }
            let sp = to_screen(n.pos, cam);
            let highlight = self.near_npc == Some(idx) && matches!(&self.mode, Mode::World);
            let bob = if self.npc_motion[idx].moving {
                (self.npc_motion[idx].anim_time * 8.0).sin() * 1.6
            } else {
                0.0
            };
            npc::draw(
                d,
                n,
                self.npc_sprites[idx].as_ref(),
                sp.x,
                sp.y + bob,
                highlight,
                self.time,
            );
        }
        if !player_drawn {
            let pp = to_screen(self.player.pos, cam);
            self.draw_player(d, pp.x, pp.y);
        }
    }

    fn draw_player(&self, d: &mut impl RaylibDraw, sx: f32, sy: f32) {
        d.draw_circle(sx as i32, sy as i32 + 2, 16.0, Color::new(0, 0, 0, 80));

        if let Some(tex) = self.player.texture() {
            let scale = player::SPRITE_SCALE;
            let pos = Vector2::new(sx - 220.0 * scale / 2.0, sy - 250.0 * scale);
            d.draw_texture_ex(tex, pos, 0.0, scale, Color::WHITE);
        } else {
            d.draw_rectangle(
                (sx - 10.0) as i32,
                (sy - 20.0) as i32,
                8,
                20,
                rgb(44, 52, 84),
            );
            d.draw_rectangle(
                (sx + 2.0) as i32,
                (sy - 20.0) as i32,
                8,
                20,
                rgb(44, 52, 84),
            );
            d.draw_rectangle(
                (sx - 14.0) as i32,
                (sy - 44.0) as i32,
                28,
                26,
                rgb(220, 220, 230),
            );
            d.draw_circle(sx as i32, (sy - 52.0) as i32, 12.0, rgb(228, 188, 152));
            d.draw_circle(sx as i32, (sy - 57.0) as i32, 11.0, rgb(60, 44, 34));
            d.draw_circle((sx - 4.0) as i32, (sy - 52.0) as i32, 1.5, rgb(30, 25, 20));
            d.draw_circle((sx + 4.0) as i32, (sy - 52.0) as i32, 1.5, rgb(30, 25, 20));
        }
    }

    fn draw_hud(&self, d: &mut impl RaylibDraw) {
        let title = match self.location {
            None => "VILA DE CHARTARUM".to_string(),
            Some(i) => self.interiors[i].name.clone(),
        };

        d.draw_rectangle(16, 16, 360, 64, Color::new(18, 20, 16, 220));
        d.draw_rectangle_lines(16, 16, 360, 64, rgb(120, 110, 80));
        d.draw_text(&title, 30, 26, 22, rgb(238, 222, 180));
        d.draw_text(
            "WASD/setas: andar   E: interagir",
            30,
            54,
            15,
            rgb(180, 180, 160),
        );

        self.draw_minimap(d);

        let prompt = if let Some(i) = self.near_npc {
            format!("[E] Falar com {}", self.npcs[i].name)
        } else if self.location.is_some() && self.near_exit {
            "[E] Sair para a vila".to_string()
        } else if let Some(i) = self.near_door {
            format!("[E] Entrar em {}", self.village.buildings[i].name)
        } else {
            String::new()
        };

        if !prompt.is_empty() {
            let w = text_width(&prompt, 20) + 40;
            let x = (SCREEN_W - w) / 2;
            let y = 632;
            d.draw_rectangle(x + 3, y + 3, w, 38, Color::new(0, 0, 0, 120));
            d.draw_rectangle(x, y, w, 38, Color::new(24, 22, 18, 235));
            d.draw_rectangle_lines(x, y, w, 38, rgb(210, 175, 95));
            draw_text_c(d, &prompt, SCREEN_W / 2, y + 9, 20, rgb(245, 230, 190));
        }

        if let Some(m) = &self.message {
            let w = text_width(&m.text, 18) + 36;
            let x = (SCREEN_W - w) / 2;
            let y = 588;
            let a = (m.timer.min(1.0) * 220.0) as u8;
            d.draw_rectangle(x, y, w, 34, Color::new(16, 14, 10, a));
            d.draw_rectangle_lines(x, y, w, 34, Color::new(200, 170, 100, a));
            draw_text_c(
                d,
                &m.text,
                SCREEN_W / 2,
                y + 8,
                18,
                Color::new(245, 230, 190, 255),
            );
        }

        d.draw_text(
            "12 lugares entraveis | 15 NPCs | minimapa no canto",
            20,
            696,
            14,
            rgb(210, 215, 190),
        );
    }

    fn draw_minimap(&self, d: &mut impl RaylibDraw) {
        let px = SCREEN_W - 304;
        let py = 16;
        let pw = 288;
        let ph = 220;

        d.draw_rectangle(px + 4, py + 4, pw, ph, Color::new(0, 0, 0, 90));
        d.draw_rectangle(px, py, pw, ph, Color::new(20, 24, 20, 240));
        d.draw_rectangle_lines(px, py, pw, ph, rgb(180, 150, 90));

        let area = Rectangle::new(
            (px + 10) as f32,
            (py + 30) as f32,
            (pw - 20) as f32,
            (ph - 40) as f32,
        );
        d.draw_rectangle(
            area.x as i32,
            area.y as i32,
            area.width as i32,
            area.height as i32,
            Color::new(10, 28, 18, 255),
        );

        let title = match self.location {
            None => "VILA",
            Some(i) => self.interiors[i].name.as_str(),
        };
        d.draw_text(title, px + 10, py + 7, 14, rgb(230, 210, 160));
        d.draw_text("MAPA", px + pw - 54, py + 7, 14, rgb(140, 130, 100));

        if let Some(i) = self.location {
            let room = &self.interiors[i];
            let s = (area.width / room.width).min(area.height / room.height);
            let ox = area.x + area.width / 2.0 - room.width * s / 2.0;
            let oy = area.y + area.height / 2.0 - room.height * s / 2.0;
            let proj = |p: Vector2| Vector2::new(ox + p.x * s, oy + p.y * s);

            d.draw_rectangle(
                ox as i32,
                oy as i32,
                (room.width * s) as i32,
                (room.height * s) as i32,
                rgb(64, 52, 40),
            );

            for (n, r) in room.obstacles.iter().enumerate() {
                if n < 5 {
                    let p = proj(Vector2::new(r.x, r.y));
                    d.draw_rectangle(
                        p.x as i32,
                        p.y as i32,
                        (r.width * s) as i32,
                        (r.height * s) as i32,
                        rgb(32, 28, 24),
                    );
                }
            }

            for (r, color) in &room.furniture {
                let p = proj(Vector2::new(r.x, r.y));
                d.draw_rectangle(
                    p.x as i32,
                    p.y as i32,
                    (r.width * s) as i32,
                    (r.height * s) as i32,
                    *color,
                );
            }

            for n in &self.npcs {
                if n.location == Some(i) {
                    let p = proj(n.pos);
                    d.draw_circle(p.x as i32, p.y as i32, 2.2, n.shirt);
                }
            }

            let ep = proj(Vector2::new(
                room.exit.x + room.exit.width / 2.0,
                room.exit.y + room.exit.height / 2.0,
            ));
            d.draw_circle(ep.x as i32, ep.y as i32, 2.5, rgb(255, 210, 90));

            let pp = proj(self.player.pos);
            d.draw_circle(pp.x as i32, pp.y as i32, 4.0, rgb(250, 250, 240));
            d.draw_circle(pp.x as i32, pp.y as i32, 2.0, rgb(220, 70, 60));
        } else {
            let s = 0.135;
            let cx = area.x + area.width / 2.0;
            let cy = area.y + area.height / 2.0;
            let ppos = self.player.pos;
            let proj = |p: Vector2| Vector2::new(cx + (p.x - ppos.x) * s, cy + (p.y - ppos.y) * s);

            let roads = [
                Rectangle::new(0.0, 980.0, 2400.0, 120.0),
                Rectangle::new(1160.0, 0.0, 120.0, 1800.0),
            ];
            for r in roads {
                let p = proj(Vector2::new(r.x, r.y));
                draw_clipped_rect(
                    d,
                    area,
                    Rectangle::new(p.x, p.y, r.width * s, r.height * s),
                    rgb(82, 74, 54),
                );
            }

            for b in &self.village.buildings {
                let p = proj(Vector2::new(b.rect.x, b.rect.y));
                draw_clipped_rect(
                    d,
                    area,
                    Rectangle::new(p.x, p.y, b.rect.width * s, b.rect.height * s),
                    b.roof,
                );
                let dp = proj(Vector2::new(
                    b.door.x + b.door.width / 2.0,
                    b.door.y + b.door.height / 2.0,
                ));
                if point_in_rect(area, dp) {
                    d.draw_circle(dp.x as i32, dp.y as i32, 2.0, rgb(255, 210, 90));
                }
            }

            let fp = proj(Vector2::new(1200.0, 900.0));
            if point_in_rect(area, fp) {
                d.draw_circle(fp.x as i32, fp.y as i32, 5.0, rgb(90, 160, 200));
            }

            for n in &self.npcs {
                if n.location.is_none() {
                    let np = proj(n.pos);
                    if point_in_rect(area, np) {
                        d.draw_circle(np.x as i32, np.y as i32, 2.0, n.shirt);
                    }
                }
            }

            d.draw_circle(cx as i32, cy as i32, 5.0, rgb(250, 250, 240));
            d.draw_circle(cx as i32, cy as i32, 3.0, rgb(220, 70, 60));
        }
    }

    fn draw_dialog(&self, d: &mut impl RaylibDraw, dlg: &DialogState) {
        let npc = &self.npcs[dlg.npc];

        d.draw_rectangle(0, 0, SCREEN_W, SCREEN_H, Color::new(0, 0, 0, 150));

        d.draw_rectangle(140, 390, 1000, 300, Color::new(28, 24, 18, 250));
        d.draw_rectangle_lines(140, 390, 1000, 300, rgb(200, 170, 100));
        d.draw_rectangle(140, 390, 1000, 4, rgb(220, 185, 100));

        let cx = 260;
        let cy = 500;
        d.draw_circle(cx, cy, 62.0, Color::new(30, 26, 20, 255));
        d.draw_circle(cx, cy, 56.0, npc.shirt);
        d.draw_circle(cx, cy + 30, 38.0, npc.shirt);
        d.draw_circle(cx, cy - 10, 26.0, npc.skin);
        d.draw_circle(cx, cy - 18, 24.0, npc.hair);
        d.draw_circle(cx - 9, cy - 6, 2.5, Color::new(30, 25, 20, 255));
        d.draw_circle(cx + 9, cy - 6, 2.5, Color::new(30, 25, 20, 255));
        match npc.hat {
            1 => {
                d.draw_rectangle(cx - 34, cy - 34, 68, 8, npc.accent);
                d.draw_rectangle(cx - 20, cy - 50, 40, 18, npc.accent);
            }
            2 => {
                d.draw_rectangle(cx - 24, cy - 34, 48, 8, npc.accent);
            }
            3 => {
                d.draw_circle(cx, cy - 24, 30.0, npc.accent);
                d.draw_circle(cx, cy - 6, 24.0, npc.skin);
            }
            _ => {}
        }

        d.draw_text(npc.name, 350, 408, 30, rgb(238, 222, 180));
        d.draw_text(npc.role, 350, 444, 17, rgb(160, 165, 145));

        let lines = wrap_text(npc.line, 72);
        for (i, line) in lines.iter().take(3).enumerate() {
            d.draw_text(line, 350, 470 + i as i32 * 22, 18, rgb(230, 230, 215));
        }

        let options = [dialog_play_rect(), dialog_close_rect()];
        let labels = ["JOGAR CARTAS", "CONTINUAR EXPLORANDO"];
        let hints = ["[J / Enter]", "[ESC]"];

        for i in 0..2 {
            let r = options[i];
            let active = dlg.choice == i || point_in_rect(r, self.mouse);
            let fill = if active {
                Color::new(74, 56, 28, 255)
            } else {
                Color::new(40, 34, 26, 255)
            };
            d.draw_rectangle(
                r.x as i32,
                r.y as i32,
                r.width as i32,
                r.height as i32,
                fill,
            );
            d.draw_rectangle_lines(
                r.x as i32,
                r.y as i32,
                r.width as i32,
                r.height as i32,
                if active {
                    rgb(240, 205, 120)
                } else {
                    rgb(110, 95, 70)
                },
            );
            d.draw_text(
                labels[i],
                r.x as i32 + 18,
                r.y as i32 + 11,
                20,
                if active {
                    rgb(250, 235, 195)
                } else {
                    rgb(200, 195, 180)
                },
            );
            d.draw_text(
                hints[i],
                (r.x + r.width) as i32 - 120,
                r.y as i32 + 13,
                15,
                rgb(180, 170, 145),
            );
            if dlg.choice == i {
                d.draw_text(">", r.x as i32 - 14, r.y as i32 + 10, 20, rgb(255, 210, 90));
            }
        }

        d.draw_text(
            "Setas: escolher   E / Enter: confirmar   ESC: sair",
            160,
            656,
            15,
            rgb(170, 170, 150),
        );
    }
}

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::new(r, g, b, 255)
}

fn to_screen(p: Vector2, cam: Vector2) -> Vector2 {
    Vector2::new(
        p.x - cam.x + SCREEN_W as f32 / 2.0,
        p.y - cam.y + SCREEN_H as f32 / 2.0,
    )
}

fn text_width(text: &str, size: i32) -> i32 {
    text.chars().count() as i32 * (size * 11 / 20)
}

fn draw_text_c(d: &mut impl RaylibDraw, text: &str, cx: i32, y: i32, size: i32, color: Color) {
    d.draw_text(text, cx - text_width(text, size) / 2, y, size, color);
}

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if current.is_empty() {
            current.push_str(word);
        } else if current.chars().count() + 1 + word.chars().count() <= max_chars {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(current);
            current = String::from(word);
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn point_in_rect(r: Rectangle, p: Vector2) -> bool {
    p.x >= r.x && p.x <= r.x + r.width && p.y >= r.y && p.y <= r.y + r.height
}

fn rects_overlap(a: &Rectangle, b: &Rectangle) -> bool {
    a.x < b.x + b.width && a.x + a.width > b.x && a.y < b.y + b.height && a.y + a.height > b.y
}

fn hash01(i: u32, salt: u32) -> f32 {
    let mut x = i
        .wrapping_mul(747796405)
        .wrapping_add(salt.wrapping_mul(2891336453));
    x ^= x >> 16;
    x = x.wrapping_mul(2246822519);
    x ^= x >> 13;
    x = x.wrapping_mul(3266489917);
    x ^= x >> 16;
    (x & 0xFFFFFF) as f32 / 16777215.0
}

fn draw_clipped_rect(d: &mut impl RaylibDraw, area: Rectangle, r: Rectangle, color: Color) {
    let x0 = r.x.max(area.x);
    let y0 = r.y.max(area.y);
    let x1 = (r.x + r.width).min(area.x + area.width);
    let y1 = (r.y + r.height).min(area.y + area.height);
    if x1 > x0 && y1 > y0 {
        d.draw_rectangle(
            x0 as i32,
            y0 as i32,
            (x1 - x0).max(1.0) as i32,
            (y1 - y0).max(1.0) as i32,
            color,
        );
    }
}

fn draw_world_rect(d: &mut impl RaylibDraw, cam: Vector2, r: Rectangle, color: Color) {
    let p = to_screen(Vector2::new(r.x, r.y), cam);
    d.draw_rectangle(
        p.x as i32,
        p.y as i32,
        r.width as i32,
        r.height as i32,
        color,
    );
}

fn draw_building(d: &mut impl RaylibDraw, cam: Vector2, b: &world::Building, near: bool) {
    let p = to_screen(Vector2::new(b.rect.x, b.rect.y), cam);
    let x = p.x as i32;
    let y = p.y as i32;
    let w = b.rect.width as i32;
    let h = b.rect.height as i32;

    d.draw_rectangle(x + 10, y + 14, w, h, Color::new(0, 0, 0, 70));
    d.draw_rectangle(x, y + 56, w, h - 56, b.wall);
    d.draw_rectangle(x - 14, y - 16, w + 28, h - 58, b.roof);
    d.draw_rectangle_lines(x - 14, y - 16, w + 28, h - 58, Color::new(30, 24, 20, 255));

    let mut sy = y - 4;
    while sy < y + h - 62 {
        d.draw_line(x - 12, sy, x + w + 12, sy, Color::new(255, 255, 255, 18));
        sy += 16;
    }
    d.draw_line(
        x - 14,
        y + (h - 58) / 2 - 16,
        x + w + 14,
        y + (h - 58) / 2 - 16,
        Color::new(255, 255, 255, 26),
    );

    d.draw_rectangle(x + 28, y + h - 50, 42, 26, rgb(255, 214, 128));
    d.draw_rectangle_lines(x + 28, y + h - 50, 42, 26, Color::new(40, 30, 20, 255));
    d.draw_rectangle(x + 150, y + h - 50, 42, 26, rgb(255, 214, 128));
    d.draw_rectangle_lines(x + 150, y + h - 50, 42, 26, Color::new(40, 30, 20, 255));

    d.draw_rectangle(
        x + 70,
        y + h - 56,
        80,
        56,
        if near {
            rgb(90, 60, 30)
        } else {
            rgb(58, 38, 24)
        },
    );
    d.draw_rectangle_lines(
        x + 70,
        y + h - 56,
        80,
        56,
        if near {
            rgb(255, 206, 84)
        } else {
            rgb(30, 20, 14)
        },
    );
    d.draw_circle(x + 140, y + h - 26, 3.0, rgb(255, 206, 84));
    d.draw_rectangle(x + 64, y + h, 92, 8, rgb(120, 105, 85));

    let tw = text_width(&b.name, 17);
    d.draw_rectangle(
        x + w / 2 - tw / 2 - 10,
        y - 46,
        tw + 20,
        26,
        Color::new(20, 18, 14, 220),
    );
    draw_text_c(d, &b.name, x + w / 2, y - 41, 17, rgb(240, 225, 190));
}

fn dialog_play_rect() -> Rectangle {
    Rectangle::new(350.0, 542.0, 740.0, 42.0)
}

fn dialog_close_rect() -> Rectangle {
    Rectangle::new(350.0, 592.0, 740.0, 42.0)
}

fn random_seed() -> u64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_nanos() as u64,
        Err(_) => 0x9E37_79B9_7F4A_7C15,
    }
}

fn outcome_text(o: Outcome) -> &'static str {
    match o {
        Outcome::Victory => "Vitoria! Voce venceu o duelo de cartas.",
        Outcome::Defeat => "Derrota... O adversario venceu o duelo.",
        Outcome::Draw => "Empate no duelo de cartas.",
        Outcome::Resigned => "Voce desistiu da partida.",
    }
}
