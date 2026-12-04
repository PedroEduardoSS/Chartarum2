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
    // A tecla ESC e usada pelos menus; nao deve fechar a janela.
    rl.set_exit_key(None);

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

        let spawn = Vector2::new(1180.0, 770.0);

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
        if i >= self.interiors.len() {
            return;
        }
        // Guarda um ponto seguro fora da porta para o retorno a vila.
        let door = self.village.buildings[i].door;
        self.return_pos = Vector2::new(
            self.player
                .pos
                .x
                .clamp(door.x + 12.0, door.x + door.width - 12.0),
            (door.y + door.height + 26.0).min(self.village.height - 16.0),
        );
        self.location = Some(i);
        self.player.pos = self.interiors[i].spawn;
        self.player.facing = 1;
        self.player.anim_time = 0.0;
        self.near_npc = None;
        self.near_door = None;
        self.near_exit = false;
        self.camera = Vector2::new(
            self.interiors[i].width / 2.0,
            self.interiors[i].height / 2.0,
        );
        let name = self.interiors[i].name.clone();
        self.set_message(&format!("Voce entrou em {}.", name));
    }

    fn exit_building(&mut self) {
        if self.location.is_none() {
            return;
        }
        self.location = None;
        self.mode = Mode::World;
        self.player.pos = Vector2::new(
            self.return_pos.x.clamp(24.0, self.village.width - 24.0),
            self.return_pos.y.clamp(32.0, self.village.height - 12.0),
        );
        self.player.facing = 0;
        self.player.anim_time = 0.0;
        self.camera = self.player.pos;
        // Limpa referencias do interior para a vila nao usar indices antigos.
        self.near_npc = None;
        self.near_door = None;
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
        draw_village_scene(self, d);
    }

    fn draw_interior(&self, d: &mut impl RaylibDraw, idx: usize) {
        let room = &self.interiors[idx];
        let cam = self.camera;
        let floor = vivid(room.floor, 1.25, 20.0);
        let wall = vivid(room.wall, 1.25, 16.0);
        let wall_dark = vivid(room.wall, 1.0, -30.0);
        let outline = Color::new(28, 20, 18, 255);

        d.draw_rectangle(0, 0, SCREEN_W, SCREEN_H, rgb(8, 10, 18));

        let origin = to_screen(Vector2::new(0.0, 0.0), cam);
        let ox = origin.x as i32;
        let oy = origin.y as i32;
        let w = room.width as i32;
        let h = room.height as i32;

        // piso com tabuas e quadros de 64 px
        d.draw_rectangle(ox, oy, w, h, floor);
        let mut ty = 0;
        while ty < h {
            let mut tx = 0;
            while tx < w {
                if ((tx / 64) + (ty / 64)) % 2 == 0 {
                    d.draw_rectangle(ox + tx, oy + ty, 64, 64, Color::new(255, 244, 210, 12));
                }
                tx += 64;
            }
            ty += 64;
        }
        let mut x = ox + 32;
        while x < ox + w {
            d.draw_line(x, oy, x, oy + h, Color::new(38, 24, 14, 38));
            x += 64;
        }

        // tapete vivo com moldura
        let rug = vivid(room.rug, 1.55, 38.0);
        d.draw_rectangle(ox + 326, oy + 246, 248, 158, outline);
        d.draw_rectangle(ox + 330, oy + 250, 240, 150, rug);
        d.draw_rectangle_lines(ox + 342, oy + 262, 216, 126, rgb(255, 214, 120));
        d.draw_rectangle(ox + 352, oy + 272, 196, 106, vivid(room.rug, 1.3, -18.0));
        d.draw_rectangle(ox + 420, oy + 300, 60, 50, rgb(255, 214, 120));
        d.draw_rectangle(ox + 430, oy + 310, 40, 30, rug);

        // paredes e vigas
        d.draw_rectangle(ox, oy, w, 32, wall);
        d.draw_rectangle(ox, oy, 32, h, wall);
        d.draw_rectangle(ox + w - 32, oy, 32, h, wall);
        d.draw_rectangle(ox, oy + h - 32, 370, 32, wall);
        d.draw_rectangle(ox + 530, oy + h - 32, w - 530, 32, wall);
        d.draw_rectangle(ox, oy, w, 6, vivid(room.wall, 1.1, 38.0));
        d.draw_rectangle(ox, oy + 26, w, 6, wall_dark);
        let mut bx = ox + 96;
        while bx < ox + w {
            d.draw_rectangle(bx, oy, 6, 32, wall_dark);
            bx += 96;
        }
        d.draw_rectangle_lines(ox, oy, w, h, outline);

        // janelas de vidro azul
        for wx in [ox + 96, ox + w - 152] {
            d.draw_rectangle(wx - 2, oy + 3, 56, 24, outline);
            d.draw_rectangle(wx + 2, oy + 6, 48, 16, rgb(108, 214, 246));
            d.draw_rectangle(wx + 2, oy + 6, 48, 6, rgb(188, 246, 255));
            d.draw_rectangle(wx + 24, oy + 6, 4, 16, rgb(42, 84, 104));
        }

        // moveis com contorno grosso e brilho
        for (r, color) in &room.furniture {
            let p = to_screen(Vector2::new(r.x, r.y), cam);
            let fw = r.width as i32;
            let fh = r.height as i32;
            let fc = vivid(*color, 1.3, 14.0);
            d.draw_rectangle(
                p.x as i32 + 5,
                p.y as i32 + 6,
                fw,
                fh,
                Color::new(0, 0, 0, 70),
            );
            d.draw_rectangle(p.x as i32, p.y as i32, fw, fh, fc);
            d.draw_rectangle(p.x as i32, p.y as i32, fw, 6, Color::new(255, 248, 220, 55));
            d.draw_rectangle(
                p.x as i32,
                p.y as i32 + fh - 5,
                fw,
                5,
                Color::new(28, 18, 12, 70),
            );
            if fw > 90 {
                d.draw_rectangle(
                    p.x as i32 + fw / 2 - 2,
                    p.y as i32 + 6,
                    4,
                    fh - 12,
                    Color::new(28, 18, 12, 60),
                );
            }
            d.draw_rectangle_lines(p.x as i32, p.y as i32, fw, fh, outline);
        }

        // porta de saida
        let dp = to_screen(Vector2::new(room.exit.x, room.exit.y), cam);
        let dx = dp.x as i32;
        let dy = dp.y as i32;
        let dw = room.exit.width as i32;
        let dh = room.exit.height as i32;
        let exit_color = if self.near_exit {
            rgb(176, 118, 54)
        } else {
            rgb(106, 68, 40)
        };
        d.draw_rectangle(dx - 5, dy - 5, dw + 10, dh + 10, outline);
        d.draw_rectangle(dx, dy, dw, dh, exit_color);
        let mut px = dx + 12;
        while px < dx + dw {
            d.draw_rectangle(px, dy + 4, 3, dh - 8, rgb(70, 42, 26));
            px += 18;
        }
        d.draw_rectangle_lines(
            dx,
            dy,
            dw,
            dh,
            if self.near_exit {
                rgb(255, 214, 96)
            } else {
                rgb(60, 42, 28)
            },
        );
        draw_text_c(d, "SAIDA", dx + dw / 2, dy + 24, 18, rgb(255, 236, 186));

        // luzes quentes no piso
        for (lx, ly) in [
            (200.0, 120.0),
            (700.0, 120.0),
            (200.0, 500.0),
            (700.0, 500.0),
        ] {
            let p = to_screen(Vector2::new(lx, ly), cam);
            d.draw_circle(p.x as i32, p.y as i32, 44.0, Color::new(255, 194, 96, 18));
            d.draw_rectangle(p.x as i32 - 8, p.y as i32 - 8, 16, 16, rgb(255, 208, 104));
            d.draw_rectangle(p.x as i32 - 4, p.y as i32 - 4, 8, 8, rgb(255, 248, 184));
        }

        let tw = text_width(&room.name, 16);
        d.draw_rectangle(
            ox + w / 2 - tw / 2 - 10,
            oy + 38,
            tw + 20,
            24,
            Color::new(28, 22, 18, 220),
        );
        d.draw_rectangle_lines(
            ox + w / 2 - tw / 2 - 8,
            oy + 40,
            tw + 16,
            20,
            rgb(220, 180, 108),
        );
        draw_text_c(d, &room.name, ox + w / 2, oy + 42, 16, rgb(255, 232, 180));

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
        d.draw_rectangle(
            (sx - 18.0) as i32,
            sy as i32,
            36,
            8,
            Color::new(0, 0, 0, 80),
        );
        d.draw_rectangle(
            (sx - 13.0) as i32,
            sy as i32 + 8,
            26,
            3,
            Color::new(0, 0, 0, 45),
        );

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

        d.draw_rectangle(20, 20, 360, 64, Color::new(0, 0, 0, 90));
        d.draw_rectangle(16, 16, 360, 64, Color::new(12, 44, 40, 235));
        d.draw_rectangle(16, 16, 7, 64, rgb(74, 208, 142));
        d.draw_rectangle_lines(16, 16, 360, 64, rgb(236, 200, 104));
        d.draw_rectangle_lines(19, 19, 354, 58, Color::new(255, 255, 255, 18));
        d.draw_text(&title, 34, 26, 22, rgb(255, 238, 176));
        d.draw_text(
            "WASD/setas: andar   E: interagir",
            34,
            54,
            15,
            rgb(190, 238, 208),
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
            d.draw_rectangle(x, y, w, 38, Color::new(12, 38, 36, 240));
            d.draw_rectangle_lines(x, y, w, 38, rgb(120, 232, 180));
            draw_text_c(d, &prompt, SCREEN_W / 2, y + 9, 20, rgb(245, 230, 190));
        }

        if let Some(m) = &self.message {
            let w = text_width(&m.text, 18) + 36;
            let x = (SCREEN_W - w) / 2;
            let y = 588;
            let a = (m.timer.min(1.0) * 220.0) as u8;
            d.draw_rectangle(x, y, w, 34, Color::new(14, 30, 28, a));
            d.draw_rectangle_lines(x, y, w, 34, Color::new(236, 196, 96, a));
            draw_text_c(
                d,
                &m.text,
                SCREEN_W / 2,
                y + 8,
                18,
                Color::new(245, 230, 190, 255),
            );
        }
    }

    fn draw_minimap(&self, d: &mut impl RaylibDraw) {
        let px = SCREEN_W - 304;
        let py = 16;
        let pw = 288;
        let ph = 220;

        d.draw_rectangle(px + 4, py + 4, pw, ph, Color::new(0, 0, 0, 100));
        d.draw_rectangle(px, py, pw, ph, Color::new(12, 36, 34, 245));
        d.draw_rectangle_lines(px, py, pw, ph, rgb(236, 200, 104));
        d.draw_rectangle_lines(
            px + 3,
            py + 3,
            pw - 6,
            ph - 6,
            Color::new(255, 255, 255, 16),
        );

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
            Color::new(14, 52, 36, 255),
        );

        let title = match self.location {
            None => "VILA",
            Some(i) => self.interiors[i].name.as_str(),
        };
        d.draw_text(title, px + 10, py + 7, 14, rgb(255, 236, 180));
        d.draw_text("MAPA", px + pw - 54, py + 7, 14, rgb(120, 232, 180));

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

            for w in &self.village.water {
                let p = proj(Vector2::new(w.x, w.y));
                draw_clipped_rect(
                    d,
                    area,
                    Rectangle::new(p.x, p.y, w.width * s, w.height * s),
                    rgb(48, 154, 218),
                );
            }

            let roads = [
                Rectangle::new(0.0, 790.0, 1500.0, 150.0),
                Rectangle::new(1730.0, 790.0, 670.0, 150.0),
                Rectangle::new(620.0, 560.0, 900.0, 250.0),
                Rectangle::new(1110.0, 0.0, 160.0, 570.0),
                Rectangle::new(1100.0, 930.0, 190.0, 380.0),
            ];
            for r in roads {
                let p = proj(Vector2::new(r.x, r.y));
                draw_clipped_rect(
                    d,
                    area,
                    Rectangle::new(p.x, p.y, r.width * s, r.height * s),
                    rgb(178, 164, 136),
                );
            }

            for f in &self.village.fields {
                let p = proj(Vector2::new(f.x, f.y));
                draw_clipped_rect(
                    d,
                    area,
                    Rectangle::new(p.x, p.y, f.width * s, f.height * s),
                    rgb(92, 132, 58),
                );
            }

            let bp = proj(Vector2::new(self.village.bridge.x, self.village.bridge.y));
            draw_clipped_rect(
                d,
                area,
                Rectangle::new(
                    bp.x,
                    bp.y,
                    self.village.bridge.width * s,
                    self.village.bridge.height * s,
                ),
                rgb(170, 156, 130),
            );

            for b in &self.village.buildings {
                let p = proj(Vector2::new(b.rect.x, b.rect.y));
                draw_clipped_rect(
                    d,
                    area,
                    Rectangle::new(p.x, p.y, b.rect.width * s, b.rect.height * s),
                    vivid(b.roof, 1.3, 18.0),
                );
                let dp = proj(Vector2::new(
                    b.door.x + b.door.width / 2.0,
                    b.door.y + b.door.height / 2.0,
                ));
                if point_in_rect(area, dp) {
                    d.draw_circle(dp.x as i32, dp.y as i32, 2.0, rgb(255, 210, 90));
                }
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
            d.draw_circle(cx as i32, cy as i32, 3.0, rgb(255, 88, 120));
        }
    }

    fn draw_dialog(&self, d: &mut impl RaylibDraw, dlg: &DialogState) {
        let npc = &self.npcs[dlg.npc];

        d.draw_rectangle(0, 0, SCREEN_W, SCREEN_H, Color::new(0, 0, 0, 160));

        d.draw_rectangle(136, 386, 1008, 308, Color::new(0, 0, 0, 150));
        d.draw_rectangle(140, 390, 1000, 300, Color::new(20, 30, 34, 252));
        d.draw_rectangle(140, 390, 1000, 8, rgb(52, 198, 152));
        d.draw_rectangle(140, 682, 1000, 8, rgb(232, 176, 72));
        d.draw_rectangle_lines(140, 390, 1000, 300, rgb(244, 196, 88));

        let cx = 260;
        let cy = 500;
        d.draw_circle(cx, cy, 66.0, Color::new(10, 14, 16, 255));
        d.draw_circle(cx, cy, 60.0, rgb(236, 196, 96));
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

        d.draw_text(npc.name, 350, 408, 30, rgb(255, 238, 176));
        d.draw_text(npc.role, 350, 444, 17, rgb(150, 222, 198));

        let lines = wrap_text(npc.line, 72);
        for (i, line) in lines.iter().take(3).enumerate() {
            d.draw_text(line, 350, 470 + i as i32 * 22, 18, rgb(230, 244, 230));
        }

        let options = [dialog_play_rect(), dialog_close_rect()];
        let labels = ["JOGAR CARTAS", "CONTINUAR EXPLORANDO"];
        let hints = ["[J / Enter]", "[ESC]"];

        for i in 0..2 {
            let r = options[i];
            let active = dlg.choice == i || point_in_rect(r, self.mouse);
            let fill = if active {
                Color::new(24, 104, 86, 255)
            } else {
                Color::new(30, 38, 40, 255)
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
                    rgb(120, 236, 180)
                } else {
                    rgb(90, 110, 100)
                },
            );
            d.draw_text(
                labels[i],
                r.x as i32 + 18,
                r.y as i32 + 11,
                20,
                if active {
                    rgb(244, 255, 228)
                } else {
                    rgb(190, 204, 196)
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
            rgb(160, 220, 198),
        );
    }
}

fn draw_village_scene(game: &Game, d: &mut impl RaylibDraw) {
    let cam = game.camera;
    let time = game.time;
    let v = &game.village;

    d.draw_rectangle(0, 0, SCREEN_W, SCREEN_H, rgb(32, 104, 58));

    // Grama viva em blocos de 64 px, com tufos e pequenas flores.
    let tile = 64.0;
    let tx0 = ((cam.x - SCREEN_W as f32 / 2.0) / tile).floor() as i32 - 1;
    let tx1 = ((cam.x + SCREEN_W as f32 / 2.0) / tile).ceil() as i32 + 1;
    let ty0 = ((cam.y - SCREEN_H as f32 / 2.0) / tile).floor() as i32 - 1;
    let ty1 = ((cam.y + SCREEN_H as f32 / 2.0) / tile).ceil() as i32 + 1;
    for ty in ty0..=ty1 {
        for tx in tx0..=tx1 {
            let p = to_screen(Vector2::new(tx as f32 * tile, ty as f32 * tile), cam);
            let base = if (tx + ty) & 1 == 0 {
                rgb(58, 154, 81)
            } else {
                rgb(49, 136, 72)
            };
            d.draw_rectangle(p.x as i32, p.y as i32, 65, 65, base);
            for k in 0..3u32 {
                let hx = hash01((tx * 97 + ty * 53).wrapping_add(k as i32 * 13) as u32, 41);
                let hy = hash01((tx * 31 + ty * 71).wrapping_add(k as i32 * 29) as u32, 73);
                let c = if k % 2 == 0 {
                    rgb(82, 184, 98)
                } else {
                    rgb(39, 122, 68)
                };
                d.draw_rectangle(
                    p.x as i32 + (hx * 56.0) as i32,
                    p.y as i32 + (hy * 56.0) as i32,
                    4,
                    4,
                    c,
                );
            }
        }
    }

    for i in 0..520u32 {
        let x = hash01(i, 11) * v.width;
        let y = hash01(i, 23) * v.height;
        let sp = to_screen(Vector2::new(x, y), cam);
        if sp.x > -10.0
            && sp.x < SCREEN_W as f32 + 10.0
            && sp.y > -10.0
            && sp.y < SCREEN_H as f32 + 10.0
        {
            let color = if i % 7 == 0 {
                rgb(130, 220, 108)
            } else if i % 5 == 0 {
                rgb(36, 120, 64)
            } else {
                rgb(76, 184, 92)
            };
            d.draw_rectangle(sp.x as i32, sp.y as i32, 2, 6, color);
        }
    }

    for i in 0..150u32 {
        let fx = hash01(i, 211) * v.width;
        let fy = hash01(i, 307) * v.height;
        let sp = to_screen(Vector2::new(fx, fy), cam);
        if sp.x < -10.0
            || sp.x > SCREEN_W as f32 + 10.0
            || sp.y < -10.0
            || sp.y > SCREEN_H as f32 + 10.0
        {
            continue;
        }
        let petal = match i % 4 {
            0 => rgb(255, 92, 142),
            1 => rgb(255, 212, 72),
            2 => rgb(128, 198, 255),
            _ => rgb(238, 128, 255),
        };
        d.draw_rectangle(sp.x as i32, sp.y as i32 - 3, 2, 5, rgb(44, 134, 68));
        d.draw_rectangle(sp.x as i32, sp.y as i32, 6, 6, petal);
        d.draw_rectangle(sp.x as i32 + 2, sp.y as i32 + 2, 2, 2, rgb(255, 246, 180));
    }

    draw_mountains(d, cam);
    draw_river(d, cam, &v.water, time);

    // Estradas de pedra e terra.
    draw_cobbles(
        d,
        cam,
        Rectangle::new(0.0, 790.0, 1500.0, 150.0),
        rgb(154, 146, 128),
        rgb(98, 90, 78),
        0,
    );
    draw_cobbles(
        d,
        cam,
        Rectangle::new(1730.0, 790.0, 670.0, 150.0),
        rgb(154, 146, 128),
        rgb(98, 90, 78),
        3,
    );
    draw_cobbles(
        d,
        cam,
        Rectangle::new(620.0, 560.0, 900.0, 250.0),
        rgb(170, 158, 136),
        rgb(112, 102, 86),
        2,
    );
    draw_dirt_path(d, cam, Rectangle::new(1110.0, 0.0, 160.0, 570.0), 4);
    draw_dirt_path(d, cam, Rectangle::new(1100.0, 930.0, 190.0, 380.0), 8);
    draw_dirt_path(d, cam, Rectangle::new(0.0, 335.0, 760.0, 80.0), 5);
    draw_dirt_path(d, cam, Rectangle::new(1250.0, 930.0, 200.0, 70.0), 6);
    draw_dirt_path(d, cam, Rectangle::new(1740.0, 930.0, 260.0, 80.0), 7);

    // Trilhas curtas até as portas.
    for b in &v.buildings {
        let path = Rectangle::new(b.door.x - 18.0, b.door.y - 4.0, b.door.width + 36.0, 88.0);
        draw_dirt_path(d, cam, path, 9);
    }

    draw_fields(d, cam, &v.fields);
    draw_gardens(d, cam, &v.gardens);
    draw_bridge(d, cam, v.bridge);

    // Floresta de coníferas ao redor da vila.
    for (i, (p, r)) in v.pines.iter().enumerate() {
        draw_pine(d, cam, *p, *r, i, time);
    }
    for (i, (p, r)) in v.trees.iter().enumerate() {
        draw_tree(d, cam, *p, *r, i, time);
    }

    // Construções principais.
    for (i, b) in v.buildings.iter().enumerate() {
        draw_building(d, cam, b, game.near_door == Some(i), time);
    }

    // Barracas, estandartes e postes.
    draw_stall(d, cam, 690.0, 780.0, time);
    draw_stall(d, cam, 1010.0, 700.0, time);
    draw_banner(d, cam, 1050.0, 590.0, rgb(176, 48, 54));
    draw_banner(d, cam, 1440.0, 590.0, rgb(176, 48, 54));
    draw_banner(d, cam, 970.0, 930.0, rgb(56, 124, 154));
    draw_signpost(d, cam, 1070.0, 890.0);
    let lamps = [
        (740.0, 760.0),
        (980.0, 760.0),
        (1200.0, 760.0),
        (1500.0, 750.0),
        (760.0, 960.0),
        (1380.0, 930.0),
        (1810.0, 980.0),
        (2050.0, 920.0),
    ];
    for (i, (lx, ly)) in lamps.iter().enumerate() {
        draw_lamp(d, cam, *lx, *ly, time, i);
    }

    game.draw_characters(d, cam);
}

fn draw_mountains(d: &mut impl RaylibDraw, cam: Vector2) {
    let rock = rgb(108, 88, 70);
    let rock_light = rgb(146, 120, 92);
    let rock_dark = rgb(64, 52, 44);
    let outline = rgb(42, 34, 30);
    draw_world_rect(
        d,
        cam,
        Rectangle::new(1400.0, 300.0, 1000.0, 230.0),
        rock_dark,
    );
    let peaks = [
        (1550.0, 455.0, 300.0, 250.0),
        (1790.0, 470.0, 370.0, 320.0),
        (2020.0, 465.0, 330.0, 280.0),
        (2250.0, 450.0, 300.0, 235.0),
    ];
    for (cx, by, width, height) in peaks {
        let steps = 11;
        for s in 0..steps {
            let t = s as f32 / (steps - 1) as f32;
            let w = width * (1.0 - t * 0.82);
            let y = by - t * height;
            let p = to_screen(Vector2::new(cx, y), cam);
            let col = if s % 3 == 0 { rock_light } else { rock };
            d.draw_rectangle(
                p.x as i32 - w as i32 / 2 - 4,
                p.y as i32,
                w as i32 + 8,
                28,
                outline,
            );
            d.draw_rectangle(p.x as i32 - w as i32 / 2, p.y as i32 + 3, w as i32, 24, col);
        }
        let p = to_screen(Vector2::new(cx - width * 0.22, by - height * 0.38), cam);
        d.draw_rectangle(p.x as i32, p.y as i32, 12, 90, rock_dark);
        let q = to_screen(Vector2::new(cx + width * 0.18, by - height * 0.5), cam);
        d.draw_rectangle(q.x as i32, q.y as i32, 9, 70, rock_light);
    }
    // Entrada da caverna na montanha.
    let cave = to_screen(Vector2::new(2010.0, 430.0), cam);
    d.draw_circle(cave.x as i32, cave.y as i32, 48.0, outline);
    d.draw_rectangle(cave.x as i32 - 48, cave.y as i32, 96, 70, outline);
    d.draw_circle(cave.x as i32, cave.y as i32, 38.0, rgb(28, 24, 24));
    d.draw_rectangle(cave.x as i32 - 38, cave.y as i32, 76, 70, rgb(28, 24, 24));
    d.draw_rectangle(cave.x as i32 - 50, cave.y as i32 - 28, 12, 96, rock_light);
    d.draw_rectangle(cave.x as i32 + 38, cave.y as i32 - 28, 12, 96, rock_light);
}

fn draw_river(d: &mut impl RaylibDraw, cam: Vector2, water: &[Rectangle], time: f32) {
    for w in water {
        draw_world_rect(
            d,
            cam,
            Rectangle::new(w.x - 14.0, w.y - 6.0, w.width + 28.0, w.height + 12.0),
            rgb(92, 78, 54),
        );
        draw_world_rect(
            d,
            cam,
            Rectangle::new(w.x - 8.0, w.y - 4.0, w.width + 16.0, w.height + 8.0),
            rgb(120, 102, 66),
        );
    }
    for w in water {
        draw_world_rect(d, cam, *w, rgb(28, 116, 180));
        draw_world_rect(
            d,
            cam,
            Rectangle::new(w.x + 10.0, w.y + 8.0, w.width - 20.0, w.height - 16.0),
            rgb(40, 156, 218),
        );
        draw_world_rect(
            d,
            cam,
            Rectangle::new(w.x + 24.0, w.y + 18.0, w.width - 48.0, w.height - 36.0),
            rgb(58, 184, 232),
        );
    }
    for (i, w) in water.iter().enumerate() {
        for k in 0..4 {
            let yy = w.y + 22.0 + k as f32 * 42.0 + (time * 20.0 + i as f32 * 11.0) % 22.0;
            if yy < w.y + w.height - 8.0 {
                let xx = w.x + 28.0 + ((k * 37 + i * 19) % 70) as f32;
                let p = to_screen(Vector2::new(xx, yy), cam);
                d.draw_rectangle(p.x as i32, p.y as i32, 42, 4, rgb(148, 232, 248));
                d.draw_rectangle(p.x as i32 + 10, p.y as i32 + 5, 20, 3, rgb(88, 204, 240));
            }
        }
    }
    let rocks = [
        (1665.0, 500.0),
        (1720.0, 620.0),
        (1580.0, 840.0),
        (1490.0, 1000.0),
        (1540.0, 1130.0),
    ];
    for (rx, ry) in rocks {
        let p = to_screen(Vector2::new(rx, ry), cam);
        d.draw_rectangle(p.x as i32, p.y as i32, 22, 12, rgb(92, 96, 100));
        d.draw_rectangle(p.x as i32 + 4, p.y as i32 - 4, 14, 8, rgb(132, 136, 138));
    }
}

fn draw_cobbles(
    d: &mut impl RaylibDraw,
    cam: Vector2,
    r: Rectangle,
    base: Color,
    line: Color,
    seed: i32,
) {
    draw_world_rect(
        d,
        cam,
        Rectangle::new(r.x - 4.0, r.y - 4.0, r.width + 8.0, r.height + 8.0),
        rgb(78, 66, 52),
    );
    draw_world_rect(d, cam, r, base);
    let mut row = 0;
    let mut y = r.y + 4.0;
    while y + 12.0 < r.y + r.height - 2.0 {
        let mut x = r.x + 4.0 + if row % 2 == 0 { 0.0 } else { 16.0 };
        let mut col = 0;
        while x + 28.0 < r.x + r.width - 2.0 {
            let p = to_screen(Vector2::new(x, y), cam);
            let tone = (row * 3 + col + seed).rem_euclid(4);
            let c = match tone {
                0 => vivid(base, 1.08, 10.0),
                1 => base,
                2 => vivid(base, 0.95, -4.0),
                _ => vivid(base, 1.03, 4.0),
            };
            d.draw_rectangle(p.x as i32, p.y as i32, 28, 12, c);
            d.draw_rectangle(p.x as i32, p.y as i32 + 11, 28, 2, line);
            x += 32.0;
            col += 1;
        }
        y += 14.0;
        row += 1;
    }
}

fn draw_dirt_path(d: &mut impl RaylibDraw, cam: Vector2, r: Rectangle, seed: i32) {
    draw_world_rect(
        d,
        cam,
        Rectangle::new(r.x - 5.0, r.y - 5.0, r.width + 10.0, r.height + 10.0),
        rgb(96, 72, 48),
    );
    draw_world_rect(d, cam, r, rgb(206, 170, 108));
    let mut row = 0;
    let mut y = r.y + 6.0;
    while y + 8.0 < r.y + r.height {
        let mut x = r.x + 8.0;
        while x + 10.0 < r.x + r.width {
            let p = to_screen(Vector2::new(x, y), cam);
            let c = if (row + seed).rem_euclid(3) == 0 {
                rgb(228, 194, 132)
            } else {
                rgb(188, 152, 94)
            };
            d.draw_rectangle(p.x as i32, p.y as i32, 10, 5, c);
            x += 34.0;
        }
        y += 22.0;
        row += 1;
    }
}

fn draw_bridge(d: &mut impl RaylibDraw, cam: Vector2, b: Rectangle) {
    draw_world_rect(
        d,
        cam,
        Rectangle::new(b.x - 10.0, b.y + 8.0, b.width + 20.0, b.height + 14.0),
        Color::new(0, 0, 0, 80),
    );
    draw_world_rect(
        d,
        cam,
        Rectangle::new(b.x - 8.0, b.y - 10.0, b.width + 16.0, b.height + 20.0),
        rgb(70, 58, 48),
    );
    draw_world_rect(d, cam, b, rgb(154, 142, 122));
    let mut x = b.x + 6.0;
    let mut k = 0;
    while x + 26.0 < b.x + b.width {
        let p = to_screen(Vector2::new(x, b.y + 8.0), cam);
        let c = if k % 2 == 0 {
            rgb(178, 166, 144)
        } else {
            rgb(138, 128, 112)
        };
        d.draw_rectangle(p.x as i32, p.y as i32, 26, b.height as i32 - 16, c);
        d.draw_rectangle(
            p.x as i32,
            p.y as i32 + b.height as i32 - 18,
            26,
            2,
            rgb(94, 86, 74),
        );
        x += 30.0;
        k += 1;
    }
    for (yy, col) in [
        (b.y - 10.0, rgb(108, 94, 78)),
        (b.y + b.height + 2.0, rgb(108, 94, 78)),
    ] {
        draw_world_rect(
            d,
            cam,
            Rectangle::new(b.x - 8.0, yy, b.width + 16.0, 12.0),
            col,
        );
        draw_world_rect(
            d,
            cam,
            Rectangle::new(b.x - 8.0, yy, b.width + 16.0, 4.0),
            rgb(176, 162, 136),
        );
    }
    let mut px = b.x;
    while px < b.x + b.width {
        for yy in [b.y - 14.0, b.y + b.height - 2.0] {
            draw_world_rect(d, cam, Rectangle::new(px, yy, 8.0, 24.0), rgb(96, 82, 66));
            draw_world_rect(
                d,
                cam,
                Rectangle::new(px + 2.0, yy + 2.0, 4.0, 6.0),
                rgb(184, 168, 138),
            );
        }
        px += 42.0;
    }
}

fn draw_fields(d: &mut impl RaylibDraw, cam: Vector2, fields: &[Rectangle]) {
    for (fi, f) in fields.iter().enumerate() {
        draw_world_rect(
            d,
            cam,
            Rectangle::new(f.x - 8.0, f.y - 8.0, f.width + 16.0, f.height + 16.0),
            rgb(88, 70, 44),
        );
        draw_world_rect(d, cam, *f, rgb(122, 84, 50));
        let mut row = 0;
        let mut y = f.y + 18.0;
        while y + 16.0 < f.y + f.height - 16.0 {
            let p = to_screen(Vector2::new(f.x + 16.0, y), cam);
            d.draw_rectangle(
                p.x as i32,
                p.y as i32,
                f.width as i32 - 32,
                4,
                rgb(84, 58, 36),
            );
            let mut x = f.x + 28.0;
            while x + 12.0 < f.x + f.width - 18.0 {
                let q = to_screen(Vector2::new(x, y - 10.0), cam);
                if fi % 2 == 0 {
                    d.draw_rectangle(q.x as i32, q.y as i32, 3, 18, rgb(214, 174, 62));
                    d.draw_rectangle(q.x as i32 - 2, q.y as i32, 7, 6, rgb(246, 210, 88));
                } else {
                    d.draw_circle(q.x as i32, q.y as i32 + 6, 7.0, rgb(86, 158, 64));
                    d.draw_circle(q.x as i32 - 3, q.y as i32 + 4, 4.0, rgb(130, 198, 76));
                }
                x += 30.0;
            }
            y += 30.0;
            row += 1;
        }
        draw_fence_rect(d, cam, *f);
        if fi == 0 {
            let s = to_screen(Vector2::new(f.x + f.width - 26.0, f.y + 40.0), cam);
            d.draw_rectangle(s.x as i32, s.y as i32, 6, 44, rgb(102, 70, 38));
            d.draw_rectangle(s.x as i32 - 14, s.y as i32 + 4, 34, 6, rgb(102, 70, 38));
            d.draw_rectangle(s.x as i32 - 10, s.y as i32 - 8, 26, 16, rgb(212, 178, 92));
            d.draw_rectangle(s.x as i32 - 4, s.y as i32, 14, 4, rgb(94, 60, 38));
        }
        let _ = row;
    }
}

fn draw_fence_rect(d: &mut impl RaylibDraw, cam: Vector2, r: Rectangle) {
    let post = rgb(124, 90, 52);
    let post_light = rgb(172, 132, 78);
    let mut x = r.x;
    while x <= r.x + r.width {
        for y in [r.y - 8.0, r.y + r.height - 4.0] {
            draw_world_rect(d, cam, Rectangle::new(x, y, 7.0, 24.0), post);
            draw_world_rect(
                d,
                cam,
                Rectangle::new(x + 1.0, y + 1.0, 4.0, 5.0),
                post_light,
            );
        }
        x += 30.0;
    }
    let mut y = r.y;
    while y <= r.y + r.height {
        for x in [r.x - 8.0, r.x + r.width - 4.0] {
            draw_world_rect(d, cam, Rectangle::new(x, y, 7.0, 24.0), post);
            draw_world_rect(
                d,
                cam,
                Rectangle::new(x + 1.0, y + 1.0, 4.0, 5.0),
                post_light,
            );
        }
        y += 30.0;
    }
    draw_world_rect(
        d,
        cam,
        Rectangle::new(r.x - 8.0, r.y - 2.0, r.width + 8.0, 5.0),
        post,
    );
    draw_world_rect(
        d,
        cam,
        Rectangle::new(r.x - 8.0, r.y + r.height - 2.0, r.width + 8.0, 5.0),
        post,
    );
    draw_world_rect(
        d,
        cam,
        Rectangle::new(r.x - 8.0, r.y - 2.0, 5.0, r.height + 8.0),
        post,
    );
    draw_world_rect(
        d,
        cam,
        Rectangle::new(r.x + r.width - 2.0, r.y - 2.0, 5.0, r.height + 8.0),
        post,
    );
}

fn draw_gardens(d: &mut impl RaylibDraw, cam: Vector2, gardens: &[Rectangle]) {
    for (gi, g) in gardens.iter().enumerate() {
        draw_world_rect(
            d,
            cam,
            Rectangle::new(g.x - 6.0, g.y - 6.0, g.width + 12.0, g.height + 12.0),
            rgb(92, 66, 42),
        );
        draw_world_rect(d, cam, *g, rgb(126, 86, 50));
        let mut y = g.y + 16.0;
        while y + 10.0 < g.y + g.height - 10.0 {
            let p = to_screen(Vector2::new(g.x + 12.0, y), cam);
            d.draw_rectangle(
                p.x as i32,
                p.y as i32,
                g.width as i32 - 24,
                3,
                rgb(88, 58, 36),
            );
            let mut x = g.x + 24.0;
            while x + 10.0 < g.x + g.width - 12.0 {
                let q = to_screen(Vector2::new(x, y - 8.0), cam);
                let c = if (gi as i32 + (x as i32 / 20)) % 3 == 0 {
                    rgb(255, 116, 156)
                } else {
                    rgb(240, 198, 82)
                };
                d.draw_rectangle(q.x as i32, q.y as i32, 2, 10, rgb(62, 138, 64));
                d.draw_rectangle(q.x as i32 - 2, q.y as i32 - 2, 6, 6, c);
                d.draw_rectangle(q.x as i32, q.y as i32, 2, 2, rgb(255, 246, 188));
                x += 26.0;
            }
            y += 24.0;
        }
        draw_fence_rect(d, cam, *g);
    }
}

fn draw_pine(d: &mut impl RaylibDraw, cam: Vector2, p: Vector2, r: f32, idx: usize, _time: f32) {
    let sp = to_screen(p, cam);
    if sp.x < -160.0
        || sp.x > SCREEN_W as f32 + 160.0
        || sp.y < -220.0
        || sp.y > SCREEN_H as f32 + 160.0
    {
        return;
    }
    let x = sp.x as i32;
    let y = sp.y as i32;
    d.draw_rectangle(
        x - r as i32,
        y - 6,
        (r as i32) * 2,
        12,
        Color::new(0, 0, 0, 60),
    );
    d.draw_rectangle(x - 5, y - 24, 10, 28, rgb(76, 48, 30));
    d.draw_rectangle(x - 2, y - 20, 4, 20, rgb(126, 84, 50));
    for layer in 0..5 {
        let half = r * (1.0 - layer as f32 * 0.16);
        let yy = y - 12 - layer * 17;
        let yyf = yy as f32;
        let xf = x as f32;
        let apex = yyf - r * 0.82;
        let dark = if (idx as i32 + layer) % 3 == 0 {
            rgb(22, 98, 56)
        } else {
            rgb(18, 82, 48)
        };
        let light = if (idx as i32 + layer) % 2 == 0 {
            rgb(58, 164, 88)
        } else {
            rgb(44, 140, 78)
        };
        d.draw_triangle(
            Vector2::new(xf - half - 3.0, yyf + 3.0),
            Vector2::new(xf + half + 3.0, yyf + 3.0),
            Vector2::new(xf, apex - 3.0),
            rgb(14, 56, 38),
        );
        d.draw_triangle(
            Vector2::new(xf - half, yyf),
            Vector2::new(xf + half, yyf),
            Vector2::new(xf, apex),
            dark,
        );
        d.draw_triangle(
            Vector2::new(xf - half + 5.0, yyf - 2.0),
            Vector2::new(xf + half - 4.0, yyf - 2.0),
            Vector2::new(xf, apex + 4.0),
            light,
        );
    }
}

fn draw_tree(
    d: &mut impl RaylibDraw,
    cam: Vector2,
    p: Vector2,
    radius: f32,
    idx: usize,
    _time: f32,
) {
    let sp = to_screen(p, cam);
    if sp.x < -180.0
        || sp.x > SCREEN_W as f32 + 180.0
        || sp.y < -220.0
        || sp.y > SCREEN_H as f32 + 160.0
    {
        return;
    }
    let x = sp.x as i32;
    let y = sp.y as i32;
    let r = radius as i32;
    let cw = r * 2;
    d.draw_rectangle(x - cw / 2 + 10, y + 2, cw, 12, Color::new(0, 0, 0, 60));
    d.draw_rectangle(x - 10, y - 32, 20, 38, rgb(60, 40, 28));
    d.draw_rectangle(x - 6, y - 28, 5, 30, rgb(120, 80, 46));
    d.draw_rectangle(x - cw / 2 - 6, y - 66 - r, cw + 12, r + 38, rgb(16, 72, 40));
    d.draw_rectangle(x - cw / 2, y - 60 - r, cw, r + 28, rgb(28, 122, 64));
    d.draw_rectangle(
        x - cw / 2 + 8,
        y - 72 - r,
        cw - 16,
        r + 16,
        rgb(46, 160, 82),
    );
    d.draw_rectangle(x - cw / 2 + 18, y - 84 - r, cw - 36, r, rgb(78, 200, 94));
    d.draw_rectangle(x - cw / 2 + 12, y - 78 - r, 10, 10, rgb(132, 236, 116));
    d.draw_rectangle(x + cw / 2 - 26, y - 54 - r, 8, 8, rgb(62, 180, 90));
    if idx % 3 == 0 {
        d.draw_rectangle(x - 10, y - 54 - r, 5, 5, rgb(246, 78, 74));
        d.draw_rectangle(x + 14, y - 66 - r, 5, 5, rgb(246, 78, 74));
    }
}

fn draw_stall(d: &mut impl RaylibDraw, cam: Vector2, wx: f32, wy: f32, time: f32) {
    let p = to_screen(Vector2::new(wx, wy), cam);
    let x = p.x as i32;
    let y = p.y as i32;
    d.draw_rectangle(x - 52, y - 6, 104, 12, Color::new(0, 0, 0, 70));
    d.draw_rectangle(x - 44, y - 42, 8, 44, rgb(94, 62, 38));
    d.draw_rectangle(x + 36, y - 42, 8, 44, rgb(94, 62, 38));
    d.draw_rectangle(x - 48, y - 12, 96, 18, rgb(126, 84, 48));
    d.draw_rectangle(x - 48, y - 12, 96, 4, rgb(186, 134, 78));
    for k in 0..8 {
        let c = if k % 2 == 0 {
            rgb(238, 222, 190)
        } else {
            rgb(190, 62, 58)
        };
        d.draw_rectangle(x - 52 + k * 13, y - 48, 13, 14, c);
    }
    d.draw_rectangle(x - 52, y - 50, 104, 4, rgb(92, 58, 40));
    for k in 0..4 {
        let c = match k % 3 {
            0 => rgb(226, 180, 58),
            1 => rgb(206, 76, 70),
            _ => rgb(84, 168, 82),
        };
        d.draw_circle(x - 26 + k * 17, y - 20 + (k % 2) * 3, 6.0, c);
    }
    let sway = (time * 2.0 + wx).sin() * 2.0;
    d.draw_rectangle(x + 54, y - 34 + sway as i32, 18, 22, rgb(176, 142, 88));
    d.draw_rectangle(x + 54, y - 34 + sway as i32, 18, 4, rgb(214, 178, 112));
}

fn draw_banner(d: &mut impl RaylibDraw, cam: Vector2, wx: f32, wy: f32, color: Color) {
    let p = to_screen(Vector2::new(wx, wy), cam);
    let x = p.x as i32;
    let y = p.y as i32;
    d.draw_rectangle(x - 3, y - 94, 7, 94, rgb(72, 50, 34));
    d.draw_rectangle(x - 20, y - 92, 42, 7, rgb(174, 136, 80));
    d.draw_rectangle(x + 5, y - 88, 34, 48, color);
    d.draw_rectangle(x + 8, y - 85, 28, 8, vivid(color, 1.25, 22.0));
    d.draw_rectangle(x + 5, y - 40, 34, 7, vivid(color, 0.8, -28.0));
    d.draw_rectangle(x + 14, y - 74, 10, 10, rgb(244, 216, 120));
}

fn draw_signpost(d: &mut impl RaylibDraw, cam: Vector2, wx: f32, wy: f32) {
    let p = to_screen(Vector2::new(wx, wy), cam);
    let x = p.x as i32;
    let y = p.y as i32;
    d.draw_rectangle(x - 4, y - 54, 8, 58, rgb(84, 58, 38));
    d.draw_rectangle(x - 34, y - 86, 68, 38, rgb(58, 40, 28));
    d.draw_rectangle(x - 30, y - 82, 60, 30, rgb(184, 144, 86));
    d.draw_rectangle(x - 26, y - 78, 52, 4, rgb(120, 88, 54));
    d.draw_text("CHARTARUM", x - 28, y - 70, 10, rgb(74, 46, 28));
    d.draw_text("VILA", x - 16, y - 58, 10, rgb(74, 46, 28));
}

fn draw_lamp(d: &mut impl RaylibDraw, cam: Vector2, wx: f32, wy: f32, time: f32, idx: usize) {
    let sp = to_screen(Vector2::new(wx, wy), cam);
    if sp.x < -60.0
        || sp.x > SCREEN_W as f32 + 60.0
        || sp.y < -90.0
        || sp.y > SCREEN_H as f32 + 60.0
    {
        return;
    }
    let pulse = 0.75 + 0.25 * (time * 3.0 + idx as f32).sin();
    d.draw_circle(
        sp.x as i32,
        sp.y as i32 - 42,
        34.0,
        Color::new(255, 208, 96, (28.0 * pulse) as u8),
    );
    d.draw_circle(
        sp.x as i32,
        sp.y as i32 - 42,
        18.0,
        Color::new(255, 224, 120, (48.0 * pulse) as u8),
    );
    d.draw_rectangle(sp.x as i32 - 4, sp.y as i32 - 40, 8, 44, rgb(38, 32, 28));
    d.draw_rectangle(sp.x as i32 - 10, sp.y as i32 - 50, 20, 18, rgb(40, 34, 30));
    d.draw_rectangle(
        sp.x as i32 - 7,
        sp.y as i32 - 47,
        14,
        10,
        rgb(255, 220, 110),
    );
    d.draw_rectangle(sp.x as i32 - 3, sp.y as i32 - 46, 5, 5, rgb(255, 250, 190));
    d.draw_rectangle(sp.x as i32 - 8, sp.y as i32 + 2, 16, 4, rgb(74, 58, 42));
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

fn vivid(c: Color, gain: f32, lift: f32) -> Color {
    let ch = |v: u8| (((v as f32 - 128.0) * gain + 128.0 + lift).clamp(0.0, 255.0)) as u8;
    Color::new(ch(c.r), ch(c.g), ch(c.b), c.a)
}

fn draw_building(
    d: &mut impl RaylibDraw,
    cam: Vector2,
    b: &world::Building,
    near: bool,
    time: f32,
) {
    let p = to_screen(Vector2::new(b.rect.x, b.rect.y), cam);
    let x = p.x as i32;
    let y = p.y as i32;
    let w = b.rect.width as i32;
    let h = b.rect.height as i32;

    let roof = vivid(b.roof, 1.35, 16.0);
    let roof_dark = vivid(b.roof, 1.1, -20.0);
    let roof_light = vivid(b.roof, 1.2, 48.0);
    let wall = vivid(b.wall, 1.1, 18.0);
    let wall_dark = vivid(b.wall, 1.0, -28.0);
    let outline = Color::new(24, 20, 20, 255);

    // sombra e parede em blocos
    d.draw_rectangle(x + 14, y + 18, w, h, Color::new(0, 0, 0, 80));
    d.draw_rectangle(x, y + 58, w, h - 58, wall);
    d.draw_rectangle(x, y + 58, w, 6, vivid(b.wall, 1.15, 32.0));
    d.draw_rectangle(x + w - 14, y + 64, 14, h - 64, wall_dark);
    d.draw_rectangle_lines(x, y + 58, w, h - 58, outline);

    // telhado em degraus
    d.draw_rectangle(x - 18, y - 20, w + 36, h - 52, outline);
    d.draw_rectangle(x - 14, y - 16, w + 28, h - 58, roof);
    d.draw_rectangle(x - 14, y - 16, w + 28, 10, roof_light);
    d.draw_rectangle(x - 14, y + h - 78, w + 28, 6, roof_dark);

    // telhas quadradas
    let mut row = 0;
    let mut sy = y - 4;
    while sy < y + h - 66 {
        let off = if row % 2 == 0 { 0 } else { 10 };
        let mut sx = x - 10 + off;
        while sx < x + w + 8 {
            let tone = if (sx / 10 + row) % 3 == 0 {
                roof_light
            } else {
                roof_dark
            };
            d.draw_rectangle(sx, sy, 10, 4, tone);
            sx += 20;
        }
        sy += 12;
        row += 1;
    }

    // chamine
    d.draw_rectangle(x + w - 58, y - 56, 22, 40, outline);
    d.draw_rectangle(x + w - 54, y - 52, 14, 30, rgb(126, 72, 58));
    d.draw_rectangle(x + w - 58, y - 60, 22, 8, rgb(176, 116, 92));

    // janelas e floreiras
    for wx in [x + 22, x + w - 62] {
        d.draw_rectangle(wx, y + 82, 40, 38, outline);
        d.draw_rectangle(wx + 4, y + 86, 32, 30, rgb(92, 206, 238));
        d.draw_rectangle(wx + 4, y + 86, 32, 8, rgb(182, 244, 252));
        d.draw_rectangle(wx + 18, y + 86, 4, 30, rgb(46, 88, 110));
        d.draw_rectangle(wx + 4, y + 100, 32, 4, rgb(46, 88, 110));
        d.draw_rectangle(wx + 2, y + 120, 36, 10, b.trim);
        for k in 0..4 {
            let fx = wx + 6 + k * 8;
            let flower = if k % 2 == 0 {
                rgb(255, 92, 148)
            } else {
                rgb(255, 212, 72)
            };
            d.draw_rectangle(fx, y + 116, 4, 4, flower);
        }
    }

    let is_town = b.name == "Prefeitura";
    let is_mill = b.name == "Moinho";
    let is_smith = b.name == "Ferraria Brasa";

    // Torre do relogio da prefeitura, marca central da vila.
    if is_town {
        let tx = x + w / 2;
        d.draw_rectangle(tx - 42, y - 92, 84, 96, outline);
        d.draw_rectangle(tx - 36, y - 86, 72, 90, vivid(b.wall, 1.15, 28.0));
        d.draw_rectangle(tx - 36, y - 86, 72, 8, vivid(b.wall, 1.2, 46.0));
        d.draw_circle(tx, y - 64, 24.0, outline);
        d.draw_circle(tx, y - 64, 20.0, rgb(245, 226, 174));
        d.draw_circle(tx, y - 64, 16.0, rgb(208, 184, 126));
        d.draw_line(tx, y - 64, tx, y - 76, rgb(58, 44, 34));
        d.draw_line(tx, y - 64, tx + 10, y - 60, rgb(58, 44, 34));
        d.draw_circle(tx, y - 64, 3.0, rgb(58, 44, 34));
        d.draw_triangle(
            Vector2::new((tx - 50) as f32, (y - 92) as f32),
            Vector2::new((tx + 50) as f32, (y - 92) as f32),
            Vector2::new(tx as f32, (y - 166) as f32),
            outline,
        );
        d.draw_triangle(
            Vector2::new((tx - 42) as f32, (y - 98) as f32),
            Vector2::new((tx + 42) as f32, (y - 98) as f32),
            Vector2::new(tx as f32, (y - 154) as f32),
            roof,
        );
        d.draw_rectangle(tx - 2, y - 192, 4, 30, rgb(66, 48, 34));
        d.draw_triangle(
            Vector2::new((tx + 2) as f32, (y - 190) as f32),
            Vector2::new((tx + 2) as f32, (y - 174) as f32),
            Vector2::new((tx + 22) as f32, (y - 182) as f32),
            rgb(190, 56, 62),
        );
    }

    // Torre e pas do moinho, animadas.
    if is_mill {
        let cx = x + w / 2;
        d.draw_rectangle(cx - 24, y - 44, 48, 80, outline);
        d.draw_rectangle(cx - 20, y - 40, 40, 76, vivid(b.wall, 1.15, 24.0));
        d.draw_triangle(
            Vector2::new((cx - 30) as f32, (y - 44) as f32),
            Vector2::new((cx + 30) as f32, (y - 44) as f32),
            Vector2::new(cx as f32, (y - 82) as f32),
            roof_dark,
        );
        let bx = cx as f32;
        let by = (y - 34) as f32;
        for k in 0..4 {
            let a = time * 1.4 + k as f32 * 1.5708;
            let ex = bx + a.cos() * 62.0;
            let ey = by + a.sin() * 62.0;
            d.draw_line_ex(
                Vector2::new(bx, by),
                Vector2::new(ex, ey),
                7.0,
                rgb(96, 66, 42),
            );
            d.draw_line_ex(
                Vector2::new(bx, by),
                Vector2::new(ex, ey),
                3.0,
                rgb(214, 190, 148),
            );
        }
        d.draw_circle(bx as i32, by as i32, 10.0, rgb(72, 50, 34));
        d.draw_circle(bx as i32, by as i32, 5.0, rgb(232, 206, 158));
    }

    // Placa pendurada da taverna.
    if b.name == "Taverna do Cervo" {
        let sx = x + w - 6;
        d.draw_rectangle(sx, y + 92, 30, 5, rgb(62, 44, 30));
        d.draw_rectangle(sx + 20, y + 96, 3, 18, rgb(92, 70, 42));
        d.draw_rectangle(sx + 8, y + 112, 34, 28, outline);
        d.draw_rectangle(sx + 12, y + 116, 26, 20, rgb(142, 94, 52));
        d.draw_circle(sx + 25, y + 124, 6.0, rgb(230, 204, 142));
        d.draw_line(sx + 20, y + 121, sx + 25, y + 116, rgb(96, 66, 40));
        d.draw_line(sx + 30, y + 121, sx + 25, y + 116, rgb(96, 66, 40));
    }

    // Fumaca da forja.
    if is_smith {
        let sx = x + w - 47;
        for k in 0..4 {
            let t = (time * 0.55 + k as f32 * 0.25) % 1.0;
            let sy = y as f32 - 62.0 - t * 54.0;
            let rad = 7.0 + t * 11.0;
            let alpha = ((1.0 - t) * 110.0) as u8;
            d.draw_circle(sx, sy as i32, rad, Color::new(214, 214, 206, alpha));
        }
    }

    // porta e toldo listrado
    let dp = to_screen(Vector2::new(b.door.x, b.door.y), cam);
    let door_x = dp.x as i32;
    let door_y = dp.y as i32 - 6;
    d.draw_rectangle(door_x - 4, door_y - 4, 88, 62, outline);
    d.draw_rectangle(
        door_x,
        door_y,
        80,
        58,
        if near {
            rgb(148, 92, 46)
        } else {
            rgb(102, 64, 36)
        },
    );
    for k in 0..4 {
        d.draw_rectangle(door_x + 8 + k * 18, door_y + 4, 4, 50, rgb(64, 38, 24));
    }
    d.draw_circle(door_x + 68, door_y + 30, 4.0, rgb(255, 214, 96));
    if near {
        let pulse = 0.55 + 0.45 * (time * 5.0).sin().abs();
        let glow = Color::new(255, 214, 96, (190.0 * pulse) as u8);
        d.draw_rectangle_lines(door_x - 8, door_y - 8, 96, 70, glow);
    }

    d.draw_rectangle(door_x, door_y + 54, 80, 5, b.furniture);
    d.draw_rectangle(door_x - 16, door_y - 32, 112, 14, outline);
    for k in 0..7 {
        let stripe = if k % 2 == 0 {
            rgb(255, 232, 190)
        } else {
            roof_light
        };
        d.draw_rectangle(door_x - 12 + k * 15, door_y - 29, 15, 8, stripe);
    }

    // placa
    let sign_y = if is_town {
        y - 220
    } else if is_mill {
        y + 34
    } else {
        y - 52
    };
    let tw = text_width(&b.name, 17);
    d.draw_rectangle(x + w / 2 - tw / 2 - 12, sign_y, tw + 24, 28, outline);
    d.draw_rectangle(
        x + w / 2 - tw / 2 - 8,
        sign_y + 4,
        tw + 16,
        20,
        rgb(28, 24, 20),
    );
    draw_text_c(d, &b.name, x + w / 2, sign_y + 7, 17, rgb(255, 236, 186));

    d.draw_rectangle(x - 6, y + h - 2, w + 12, 10, b.trim);
    d.draw_rectangle(x - 6, y + h - 2, w + 12, 3, vivid(b.trim, 1.35, 30.0));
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
