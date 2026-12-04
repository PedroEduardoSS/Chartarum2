use raylib::prelude::*;
use std::path::{Path, PathBuf};

pub struct Npc {
    pub name: &'static str,
    pub role: &'static str,
    pub line: &'static str,
    pub pos: Vector2,
    pub location: Option<usize>,
    pub shirt: Color,
    pub pants: Color,
    pub hair: Color,
    pub skin: Color,
    pub accent: Color,
    pub hat: u8,
}

fn c(r: u8, g: u8, b: u8) -> Color {
    Color::new(r, g, b, 255)
}

pub fn make_npcs() -> Vec<Npc> {
    vec![
        Npc {
            name: "Bento",
            role: "Dono da taverna",
            line: "Bem-vindo a Taverna do Cervo! Sente-se, tome um caldo e desafie-me no jogo de cartas.",
            pos: Vector2::new(520.0, 250.0),
            location: Some(0),
            shirt: c(120, 70, 50),
            pants: c(60, 48, 40),
            hair: c(50, 40, 34),
            skin: c(228, 184, 148),
            accent: c(220, 190, 120),
            hat: 2,
        },
        Npc {
            name: "Marta",
            role: "Ferreira",
            line: "O ferro quente molda a lamina, mas e o duelo de cartas que molda a coragem.",
            pos: Vector2::new(300.0, 350.0),
            location: Some(1),
            shirt: c(70, 70, 80),
            pants: c(50, 50, 56),
            hair: c(110, 70, 40),
            skin: c(210, 160, 120),
            accent: c(200, 80, 60),
            hat: 2,
        },
        Npc {
            name: "Iolanda",
            role: "Bibliotecaria",
            line: "Cada carta conta uma historia. A sua, ao que parece, ainda esta sendo escrita.",
            pos: Vector2::new(630.0, 440.0),
            location: Some(2),
            shirt: c(70, 90, 130),
            pants: c(50, 55, 75),
            hair: c(180, 160, 120),
            skin: c(236, 196, 160),
            accent: c(120, 150, 200),
            hat: 0,
        },
        Npc {
            name: "Anselmo",
            role: "Sacerdote",
            line: "Que os deuses olhem por voce. Mas na mesa, so as cartas falam.",
            pos: Vector2::new(300.0, 480.0),
            location: Some(3),
            shirt: c(180, 170, 140),
            pants: c(85, 75, 60),
            hair: c(200, 200, 190),
            skin: c(214, 168, 128),
            accent: c(220, 200, 140),
            hat: 0,
        },
        Npc {
            name: "Rui",
            role: "Mercador",
            line: "Pecas raras, especiarias e cartas ainda mais raras. Interessado?",
            pos: Vector2::new(450.0, 300.0),
            location: Some(4),
            shirt: c(150, 110, 60),
            pants: c(80, 60, 45),
            hair: c(45, 35, 30),
            skin: c(190, 140, 100),
            accent: c(240, 200, 100),
            hat: 1,
        },
        Npc {
            name: "Clara",
            role: "Prefeita",
            line: "A vila precisa de gente decidida. Mostre-me o que sabe fazer numa partida.",
            pos: Vector2::new(450.0, 300.0),
            location: Some(5),
            shirt: c(90, 110, 90),
            pants: c(60, 60, 60),
            hair: c(80, 50, 30),
            skin: c(220, 176, 140),
            accent: c(150, 180, 120),
            hat: 0,
        },
        Npc {
            name: "Yasmin",
            role: "Cartomante",
            line: "As cartas revelam o que voce esconde. Vamos ver quem voce e de verdade.",
            pos: Vector2::new(600.0, 440.0),
            location: Some(7),
            shirt: c(110, 70, 140),
            pants: c(60, 50, 70),
            hair: c(30, 30, 40),
            skin: c(200, 150, 115),
            accent: c(220, 180, 80),
            hat: 3,
        },
        Npc {
            name: "Oldro",
            role: "Sabio",
            line: "Sente-se, jovem. A sabedoria vem devagar... mas as cartas vem rapido.",
            pos: Vector2::new(450.0, 300.0),
            location: Some(11),
            shirt: c(90, 90, 100),
            pants: c(60, 60, 65),
            hair: c(210, 210, 200),
            skin: c(200, 155, 120),
            accent: c(180, 190, 210),
            hat: 3,
        },
        Npc {
            name: "Gael",
            role: "Bardo",
            line: "Ouvi dizer que ha um duelo de cartas em cada esquina. Eu canto sobre eles.",
            pos: Vector2::new(1350.0, 1140.0),
            location: None,
            shirt: c(160, 60, 80),
            pants: c(60, 55, 60),
            hair: c(150, 100, 50),
            skin: c(230, 190, 150),
            accent: c(240, 210, 120),
            hat: 2,
        },
        Npc {
            name: "Nino",
            role: "Garoto da vila",
            line: "Um dia vou ser o maior cartista da vila! Quer treinar comigo?",
            pos: Vector2::new(1030.0, 1010.0),
            location: None,
            shirt: c(70, 140, 150),
            pants: c(60, 70, 90),
            hair: c(90, 60, 40),
            skin: c(230, 190, 150),
            accent: c(240, 150, 80),
            hat: 0,
        },
        Npc {
            name: "Helena",
            role: "Guarda",
            line: "Alto la! Ninguem entra no quartel sem antes me vencer numa partida.",
            pos: Vector2::new(1420.0, 1300.0),
            location: None,
            shirt: c(90, 100, 120),
            pants: c(55, 55, 65),
            hair: c(60, 45, 35),
            skin: c(200, 150, 115),
            accent: c(190, 190, 200),
            hat: 1,
        },
        Npc {
            name: "Tobias",
            role: "Fazendeiro",
            line: "O moinho nao para, e eu tambem nao. Jogue rapido, antes que o vento mude.",
            pos: Vector2::new(900.0, 1320.0),
            location: None,
            shirt: c(120, 100, 70),
            pants: c(70, 60, 50),
            hair: c(70, 50, 35),
            skin: c(210, 165, 125),
            accent: c(160, 180, 90),
            hat: 1,
        },
        Npc {
            name: "Livia",
            role: "Florista",
            line: "Flores e cartas: ambas precisam do tempo certo para florescer.",
            pos: Vector2::new(430.0, 620.0),
            location: None,
            shirt: c(180, 110, 140),
            pants: c(80, 65, 75),
            hair: c(210, 160, 80),
            skin: c(236, 196, 160),
            accent: c(230, 200, 120),
            hat: 0,
        },
        Npc {
            name: "Simao",
            role: "Ferreiro aposentado",
            line: "Ja fui o melhor ferreiro daqui. Hoje forjo baralhos... e derroto aprendizes.",
            pos: Vector2::new(1000.0, 500.0),
            location: None,
            shirt: c(90, 80, 70),
            pants: c(60, 55, 50),
            hair: c(180, 180, 175),
            skin: c(205, 155, 120),
            accent: c(200, 150, 80),
            hat: 2,
        },
        Npc {
            name: "Baltasar",
            role: "Viajante",
            line: "Sou apenas um viajante. Mas um viajante que nunca perdeu uma partida.",
            pos: Vector2::new(1750.0, 1050.0),
            location: None,
            shirt: c(60, 80, 90),
            pants: c(45, 50, 55),
            hair: c(35, 35, 40),
            skin: c(190, 145, 110),
            accent: c(200, 180, 100),
            hat: 1,
        },
    ]
}

pub struct NpcMotion {
    pub home: Vector2,
    pub phase: f32,
    pub radius: Vector2,
    pub speed: f32,
    pub anim_time: f32,
    pub moving: bool,
}

pub struct NpcSprite {
    pub tex: Texture2D,
    pub w: f32,
    pub h: f32,
}

pub fn make_motion(npcs: &[Npc]) -> Vec<NpcMotion> {
    npcs.iter()
        .enumerate()
        .map(|(i, n)| {
            let indoor = n.location.is_some();
            NpcMotion {
                home: n.pos,
                phase: i as f32 * 0.83 + n.pos.x * 0.011 + n.pos.y * 0.007,
                radius: if indoor {
                    Vector2::new(42.0, 30.0)
                } else {
                    Vector2::new(120.0, 78.0)
                },
                speed: 30.0 + (i % 4) as f32 * 6.0,
                anim_time: 0.0,
                moving: false,
            }
        })
        .collect()
}

fn slug(name: &str) -> String {
    let mut out = String::new();
    for ch in name.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    out
}

fn is_png(p: &Path) -> bool {
    p.extension()
        .and_then(|x| x.to_str())
        .map(|x| x.eq_ignore_ascii_case("png"))
        .unwrap_or(false)
}

fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;

    let aa: Vec<char> = a.to_lowercase().chars().collect();
    let bb: Vec<char> = b.to_lowercase().chars().collect();

    let mut i = 0;
    let mut j = 0;

    while i < aa.len() && j < bb.len() {
        if aa[i].is_ascii_digit() && bb[j].is_ascii_digit() {
            let mut ni = 0u64;
            let mut nj = 0u64;

            while i < aa.len() && aa[i].is_ascii_digit() {
                ni = ni
                    .saturating_mul(10)
                    .saturating_add((aa[i] as u8 - b'0') as u64);
                i += 1;
            }
            while j < bb.len() && bb[j].is_ascii_digit() {
                nj = nj
                    .saturating_mul(10)
                    .saturating_add((bb[j] as u8 - b'0') as u64);
                j += 1;
            }

            match ni.cmp(&nj) {
                Ordering::Equal => {}
                other => return other,
            }
        } else {
            match aa[i].cmp(&bb[j]) {
                Ordering::Equal => {
                    i += 1;
                    j += 1;
                }
                other => return other,
            }
        }
    }

    aa.len().cmp(&bb.len())
}

fn collect_pngs(dir: &Path, out: &mut Vec<PathBuf>, depth: u32) {
    if depth > 2 {
        return;
    }
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_pngs(&p, out, depth + 1);
        } else if p.is_file() && is_png(&p) {
            out.push(p);
        }
    }
}

fn first_png_in(dir: &Path) -> Option<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    collect_pngs(dir, &mut files, 0);
    files.sort_by(|a, b| {
        let sa = a.to_string_lossy().to_lowercase();
        let sb = b.to_string_lossy().to_lowercase();
        natural_cmp(&sa, &sb)
    });
    files.into_iter().next()
}

// Um design por NPC. Cada pasta em assets/npcs/ guarda as animacoes do
// personagem; usamos somente a primeira imagem dela (1.png).
const NPC_SPRITES: [(&str, &str); 15] = [
    ("Bento", "npc_chef"),
    ("Marta", "npc_artesao"),
    ("Iolanda", "npc_velhinha"),
    ("Anselmo", "npc_cidadao"),
    ("Rui", "npc_mercador"),
    ("Clara", "npc_mulher_cidade"),
    ("Yasmin", "npc_bruxo"),
    ("Oldro", "npc_mestre"),
    ("Gael", "npc_barqueiro"),
    ("Nino", "npc_crianca"),
    ("Helena", "npc_guarda"),
    ("Tobias", "npc_campones"),
    ("Livia", "npc_medica"),
    ("Simao", "npc_ferreiro"),
    ("Baltasar", "npc_viajante"),
];

fn sprite_sources() -> Vec<(String, PathBuf)> {
    for base in ["assets/npcs", "../game/assets/npcs", "../assets/npcs"] {
        let dir = Path::new(base);
        if !dir.is_dir() {
            continue;
        }

        let mut out: Vec<(String, PathBuf)> = Vec::new();

        for (npc, folder) in NPC_SPRITES.iter() {
            if let Some(first) = first_png_in(&dir.join(folder)) {
                out.push((npc.to_string(), first));
            }
        }

        if !out.is_empty() {
            return out;
        }
    }

    Vec::new()
}

pub fn load_sprites(
    rl: &mut RaylibHandle,
    thread: &RaylibThread,
    npcs: &[Npc],
) -> Vec<Option<NpcSprite>> {
    let sources = sprite_sources();
    let mut out: Vec<Option<NpcSprite>> = (0..npcs.len()).map(|_| None).collect();

    if sources.is_empty() {
        return out;
    }

    let mut used = vec![false; sources.len()];

    // 1a passada: pasta com o nome do NPC.
    for (i, n) in npcs.iter().enumerate() {
        let target = slug(n.name);
        let mut exact: Option<usize> = None;
        let mut loose: Option<usize> = None;

        for (si, (key, _)) in sources.iter().enumerate() {
            if used[si] {
                continue;
            }
            let s = slug(key);
            if s == target {
                exact = Some(si);
                break;
            }
            if loose.is_none() && (s.starts_with(&format!("{}_", target)) || s.contains(&target)) {
                loose = Some(si);
            }
        }

        if let Some(si) = exact.or(loose) {
            if let Some(path) = sources[si].1.to_str() {
                if let Ok(tex) = rl.load_texture(thread, path) {
                    let w = tex.width as f32;
                    let h = tex.height as f32;
                    out[i] = Some(NpcSprite { tex, w, h });
                    used[si] = true;
                }
            }
        }
    }

    // 2a passada: pastas que nao casaram por nome sao distribuidas
    // aos NPCs restantes, na ordem, para nenhum design ficar sem uso.
    let mut next = 0;
    for i in 0..npcs.len() {
        if out[i].is_some() {
            continue;
        }
        while next < sources.len() && used[next] {
            next += 1;
        }
        if next >= sources.len() {
            break;
        }
        if let Some(path) = sources[next].1.to_str() {
            if let Ok(tex) = rl.load_texture(thread, path) {
                tex.set_texture_filter(thread, TextureFilter::TEXTURE_FILTER_POINT);
                let w = tex.width as f32;
                let h = tex.height as f32;
                out[i] = Some(NpcSprite { tex, w, h });
            }
        }
        used[next] = true;
        next += 1;
    }

    out
}

pub fn update_motion(
    npcs: &mut [Npc],
    motion: &mut [NpcMotion],
    location: Option<usize>,
    time: f32,
    dt: f32,
    obstacles: &[Rectangle],
    width: f32,
    height: f32,
) {
    for (i, n) in npcs.iter_mut().enumerate() {
        if n.location != location {
            continue;
        }
        let m = &mut motion[i];
        m.anim_time += dt;

        // Cada NPC tem sua propria orbita (fase, raio e velocidade),
        // por isso a rotina de cada um fica diferente.
        let t = time + m.phase;
        let tx = m.home.x + (t * 0.31).sin() * m.radius.x;
        let ty = m.home.y + (t * 0.47).cos() * m.radius.y;

        let dx = tx - n.pos.x;
        let dy = ty - n.pos.y;
        let dist = (dx * dx + dy * dy).sqrt();

        m.moving = dist > 3.0;
        if m.moving {
            let step = m.speed * dt;
            let ux = dx / dist;
            let uy = dy / dist;

            let nx = n.pos.x + ux * step;
            if !blocked(nx, n.pos.y, obstacles) {
                n.pos.x = nx;
            }
            let ny = n.pos.y + uy * step;
            if !blocked(n.pos.x, ny, obstacles) {
                n.pos.y = ny;
            }
        }

        n.pos.x = n.pos.x.clamp(16.0, width - 16.0);
        n.pos.y = n.pos.y.clamp(28.0, height - 10.0);
    }
}

fn blocked(x: f32, y: f32, obstacles: &[Rectangle]) -> bool {
    let body = Rectangle::new(x - 13.0, y - 16.0, 26.0, 20.0);
    obstacles.iter().any(|o| {
        body.x < o.x + o.width
            && body.x + body.width > o.x
            && body.y < o.y + o.height
            && body.y + body.height > o.y
    })
}

pub fn draw(
    d: &mut impl RaylibDraw,
    n: &Npc,
    sprite: Option<&NpcSprite>,
    sx: f32,
    sy: f32,
    highlight: bool,
    time: f32,
) {
    d.draw_rectangle(
        (sx - 18.0) as i32,
        sy as i32,
        36,
        8,
        Color::new(0, 0, 0, 70),
    );
    d.draw_rectangle(
        (sx - 13.0) as i32,
        sy as i32 + 8,
        26,
        3,
        Color::new(0, 0, 0, 40),
    );

    if let Some(s) = sprite {
        let target_h = 76.0f32;
        let scale = if s.h > 0.0 { target_h / s.h } else { 1.0 };
        let w = s.w * scale;
        d.draw_texture_ex(
            &s.tex,
            Vector2::new(sx - w / 2.0, sy - target_h),
            0.0,
            scale,
            Color::WHITE,
        );
    } else {
        // fallback procedural, caso o PNG daquele NPC nao seja encontrado
        d.draw_rectangle((sx - 10.0) as i32, (sy - 18.0) as i32, 8, 18, n.pants);
        d.draw_rectangle((sx + 2.0) as i32, (sy - 18.0) as i32, 8, 18, n.pants);

        d.draw_rectangle((sx - 14.0) as i32, (sy - 40.0) as i32, 28, 24, n.shirt);
        d.draw_rectangle((sx - 14.0) as i32, (sy - 40.0) as i32, 28, 4, n.accent);

        d.draw_rectangle((sx - 19.0) as i32, (sy - 38.0) as i32, 6, 18, n.shirt);
        d.draw_rectangle((sx + 13.0) as i32, (sy - 38.0) as i32, 6, 18, n.shirt);

        d.draw_circle(sx as i32, (sy - 50.0) as i32, 12.0, n.skin);
        d.draw_circle(sx as i32, (sy - 55.0) as i32, 11.0, n.hair);

        d.draw_circle(
            (sx - 4.0) as i32,
            (sy - 50.0) as i32,
            1.6,
            Color::new(30, 25, 20, 255),
        );
        d.draw_circle(
            (sx + 4.0) as i32,
            (sy - 50.0) as i32,
            1.6,
            Color::new(30, 25, 20, 255),
        );

        match n.hat {
            1 => {
                d.draw_rectangle((sx - 20.0) as i32, (sy - 66.0) as i32, 40, 5, n.accent);
                d.draw_rectangle((sx - 12.0) as i32, (sy - 76.0) as i32, 24, 12, n.accent);
            }
            2 => {
                d.draw_rectangle((sx - 13.0) as i32, (sy - 62.0) as i32, 26, 6, n.accent);
            }
            3 => {
                d.draw_circle(sx as i32, (sy - 62.0) as i32, 15.0, n.accent);
                d.draw_circle(sx as i32, (sy - 50.0) as i32, 11.0, n.skin);
            }
            _ => {}
        }
    }

    if highlight {
        let bob = (time * 4.0).sin() * 3.0;
        d.draw_circle(
            sx as i32,
            (sy - 92.0 + bob) as i32,
            8.0,
            Color::new(255, 210, 90, 255),
        );
        let tw = n.name.chars().count() as i32 * (16 * 11 / 20);
        d.draw_rectangle(
            sx as i32 - tw / 2 - 6,
            (sy - 122.0 + bob) as i32,
            tw + 12,
            22,
            Color::new(14, 38, 34, 235),
        );
        d.draw_rectangle_lines(
            sx as i32 - tw / 2 - 6,
            (sy - 122.0 + bob) as i32,
            tw + 12,
            22,
            Color::new(120, 232, 180, 255),
        );
        d.draw_text(
            n.name,
            sx as i32 - tw / 2,
            (sy - 118.0 + bob) as i32,
            16,
            Color::new(255, 238, 176, 255),
        );
    }
}
