use raylib::prelude::*;

#[derive(Clone)]
pub struct Building {
    pub rect: Rectangle,
    pub door: Rectangle,
    pub name: String,
    pub roof: Color,
    pub wall: Color,
    pub trim: Color,
    pub interior_floor: Color,
    pub interior_wall: Color,
    pub furniture: Color,
}

pub struct Village {
    pub width: f32,
    pub height: f32,
    pub buildings: Vec<Building>,
    pub obstacles: Vec<Rectangle>,
    pub trees: Vec<(Vector2, f32)>,
    pub pines: Vec<(Vector2, f32)>,
    pub water: Vec<Rectangle>,
    pub bridge: Rectangle,
    pub fields: Vec<Rectangle>,
    pub gardens: Vec<Rectangle>,
}

pub struct Interior {
    pub name: String,
    pub width: f32,
    pub height: f32,
    pub obstacles: Vec<Rectangle>,
    pub furniture: Vec<(Rectangle, Color)>,
    pub floor: Color,
    pub wall: Color,
    pub rug: Color,
    pub exit: Rectangle,
    pub spawn: Vector2,
}

fn c(r: u8, g: u8, b: u8) -> Color {
    Color::new(r, g, b, 255)
}

fn make(
    name: &str,
    x: f32,
    y: f32,
    roof: Color,
    wall: Color,
    floor: Color,
    iwall: Color,
    furn: Color,
) -> Building {
    Building {
        rect: Rectangle::new(x, y, 240.0, 210.0),
        door: Rectangle::new(x + 80.0, y + 192.0, 80.0, 74.0),
        name: name.to_string(),
        roof,
        wall,
        trim: c(238, 224, 190),
        interior_floor: floor,
        interior_wall: iwall,
        furniture: furn,
    }
}

pub fn build_village() -> Village {
    let mut buildings = Vec::new();

    buildings.push(make(
        "Taverna do Cervo",
        480.0,
        760.0,
        c(128, 64, 44),
        c(196, 160, 116),
        c(96, 64, 44),
        c(140, 108, 78),
        c(120, 82, 54),
    ));
    buildings.push(make(
        "Ferraria Brasa",
        1340.0,
        420.0,
        c(74, 74, 88),
        c(160, 156, 148),
        c(72, 70, 68),
        c(102, 100, 96),
        c(96, 96, 104),
    ));
    buildings.push(make(
        "Biblioteca",
        1000.0,
        840.0,
        c(60, 88, 124),
        c(188, 176, 150),
        c(92, 78, 60),
        c(110, 96, 76),
        c(104, 82, 58),
    ));
    buildings.push(make(
        "Templo",
        810.0,
        330.0,
        c(140, 128, 100),
        c(220, 208, 180),
        c(104, 96, 82),
        c(150, 140, 120),
        c(128, 112, 88),
    ));
    buildings.push(make(
        "Mercado",
        1250.0,
        670.0,
        c(168, 118, 58),
        c(206, 184, 140),
        c(112, 88, 60),
        c(130, 104, 72),
        c(140, 108, 70),
    ));
    buildings.push(make(
        "Prefeitura",
        1110.0,
        350.0,
        c(78, 104, 84),
        c(190, 192, 176),
        c(84, 84, 76),
        c(112, 116, 104),
        c(96, 96, 86),
    ));
    buildings.push(make(
        "Alquimista",
        1820.0,
        620.0,
        c(104, 64, 128),
        c(176, 160, 188),
        c(78, 66, 88),
        c(104, 88, 116),
        c(90, 74, 110),
    ));
    buildings.push(make(
        "Guilda dos Cartistas",
        720.0,
        1010.0,
        c(136, 106, 46),
        c(208, 190, 148),
        c(96, 72, 48),
        c(120, 94, 64),
        c(126, 92, 52),
    ));
    buildings.push(make(
        "Moinho",
        2110.0,
        700.0,
        c(116, 98, 76),
        c(196, 178, 146),
        c(102, 84, 64),
        c(126, 106, 82),
        c(140, 120, 88),
    ));
    buildings.push(make(
        "Quartel",
        250.0,
        960.0,
        c(96, 78, 66),
        c(176, 164, 146),
        c(82, 76, 68),
        c(104, 98, 88),
        c(92, 86, 78),
    ));
    buildings.push(make(
        "Estabulo",
        240.0,
        390.0,
        c(124, 88, 58),
        c(180, 154, 116),
        c(106, 88, 64),
        c(128, 108, 82),
        c(146, 118, 76),
    ));
    buildings.push(make(
        "Cabana do Sabio",
        1810.0,
        1040.0,
        c(88, 68, 48),
        c(174, 148, 112),
        c(84, 64, 46),
        c(108, 84, 60),
        c(100, 76, 52),
    ));

    let mut obstacles = Vec::new();
    for b in &buildings {
        obstacles.push(b.rect);
    }

    // O rio desce da montanha, passa pela ponte e segue para o canto inferior.
    let water = vec![
        Rectangle::new(1680.0, 250.0, 150.0, 300.0),
        Rectangle::new(1610.0, 510.0, 180.0, 250.0),
        Rectangle::new(1530.0, 730.0, 200.0, 240.0),
        Rectangle::new(1450.0, 940.0, 210.0, 130.0),
        Rectangle::new(1370.0, 1040.0, 250.0, 270.0),
    ];
    let bridge = Rectangle::new(1430.0, 945.0, 320.0, 82.0);

    // A agua bloqueia o caminho, exceto na ponte.
    obstacles.push(Rectangle::new(1680.0, 250.0, 150.0, 300.0));
    obstacles.push(Rectangle::new(1610.0, 510.0, 180.0, 240.0));
    obstacles.push(Rectangle::new(1530.0, 730.0, 200.0, 215.0));
    obstacles.push(Rectangle::new(1370.0, 1027.0, 250.0, 283.0));

    // Campos de cultivo e hortas cercadas.
    let fields = vec![
        Rectangle::new(2080.0, 1050.0, 150.0, 200.0),
        Rectangle::new(2240.0, 1050.0, 150.0, 200.0),
    ];
    for f in &fields {
        obstacles.push(*f);
    }

    let gardens = vec![
        Rectangle::new(360.0, 600.0, 220.0, 130.0),
        Rectangle::new(500.0, 1020.0, 200.0, 120.0),
    ];
    for g in &gardens {
        obstacles.push(*g);
    }

    let trees = vec![
        (Vector2::new(330.0, 860.0), 50.0),
        (Vector2::new(1300.0, 620.0), 48.0),
        (Vector2::new(2300.0, 380.0), 52.0),
        (Vector2::new(2280.0, 1000.0), 50.0),
        (Vector2::new(1200.0, 1150.0), 46.0),
        (Vector2::new(560.0, 1180.0), 48.0),
        (Vector2::new(900.0, 280.0), 50.0),
        (Vector2::new(2000.0, 950.0), 46.0),
        (Vector2::new(1600.0, 1260.0), 48.0),
        (Vector2::new(80.0, 500.0), 52.0),
        (Vector2::new(2060.0, 1260.0), 50.0),
    ];
    for (p, _) in &trees {
        obstacles.push(Rectangle::new(p.x - 16.0, p.y - 10.0, 32.0, 24.0));
    }

    // Floresta de coniferas nas bordas, como na referencia.
    let mut pines: Vec<(Vector2, f32)> = Vec::new();
    for i in 0..30 {
        let x = 55.0 + i as f32 * 48.0;
        let y = 82.0 + ((i * 37) % 68) as f32;
        pines.push((Vector2::new(x, y), 32.0 + (i % 4) as f32 * 4.0));
    }
    for i in 0..18 {
        let x = 62.0 + (i % 2) as f32 * 62.0;
        let y = 250.0 + i as f32 * 54.0;
        if y > 300.0 && y < 450.0 {
            continue;
        }
        pines.push((Vector2::new(x, y), 34.0 + (i % 3) as f32 * 4.0));
    }
    for i in 0..14 {
        let x = 130.0 + i as f32 * 92.0;
        let y = 202.0 + ((i * 29) % 54) as f32;
        pines.push((Vector2::new(x, y), 31.0 + (i % 3) as f32 * 4.0));
    }
    for i in 0..14 {
        let x = 80.0 + i as f32 * 118.0;
        let y = 1200.0 + (i % 3) as f32 * 22.0;
        pines.push((Vector2::new(x, y), 34.0 + (i % 4) as f32 * 3.0));
    }
    for (p, _) in &pines {
        obstacles.push(Rectangle::new(p.x - 15.0, p.y - 8.0, 30.0, 20.0));
    }

    Village {
        width: 2400.0,
        height: 1310.0,
        buildings,
        obstacles,
        trees,
        pines,
        water,
        bridge,
        fields,
        gardens,
    }
}

pub fn build_interiors(village: &Village) -> Vec<Interior> {
    village
        .buildings
        .iter()
        .enumerate()
        .map(|(i, b)| build_interior(i, b))
        .collect()
}

fn build_interior(index: usize, b: &Building) -> Interior {
    let w = 900.0;
    let h = 620.0;

    let wood = c(112, 76, 50);
    let dark = c(78, 52, 36);
    let metal = c(96, 100, 108);
    let fabric = c(120, 46, 54);
    let stone = c(130, 128, 120);
    let barrel = c(126, 88, 52);

    let mut furniture: Vec<(Rectangle, Color)> = Vec::new();

    match index {
        0 => {
            furniture.push((Rectangle::new(120.0, 130.0, 300.0, 52.0), dark));
            furniture.push((Rectangle::new(600.0, 180.0, 100.0, 64.0), wood));
            furniture.push((Rectangle::new(640.0, 380.0, 100.0, 64.0), wood));
            furniture.push((Rectangle::new(150.0, 430.0, 50.0, 50.0), barrel));
            furniture.push((Rectangle::new(214.0, 430.0, 50.0, 50.0), barrel));
        }
        1 => {
            furniture.push((Rectangle::new(600.0, 100.0, 200.0, 80.0), metal));
            furniture.push((Rectangle::new(400.0, 300.0, 70.0, 50.0), metal));
            furniture.push((Rectangle::new(150.0, 150.0, 120.0, 60.0), wood));
        }
        2 => {
            furniture.push((Rectangle::new(80.0, 80.0, 740.0, 40.0), wood));
            furniture.push((Rectangle::new(80.0, 160.0, 40.0, 280.0), wood));
            furniture.push((Rectangle::new(350.0, 300.0, 200.0, 80.0), wood));
        }
        3 => {
            furniture.push((Rectangle::new(350.0, 90.0, 200.0, 60.0), stone));
            furniture.push((Rectangle::new(250.0, 260.0, 160.0, 40.0), wood));
            furniture.push((Rectangle::new(490.0, 260.0, 160.0, 40.0), wood));
            furniture.push((Rectangle::new(250.0, 360.0, 160.0, 40.0), wood));
            furniture.push((Rectangle::new(490.0, 360.0, 160.0, 40.0), wood));
        }
        4 => {
            furniture.push((Rectangle::new(100.0, 120.0, 80.0, 80.0), wood));
            furniture.push((Rectangle::new(220.0, 120.0, 80.0, 80.0), wood));
            furniture.push((Rectangle::new(650.0, 140.0, 120.0, 70.0), fabric));
            furniture.push((Rectangle::new(700.0, 300.0, 100.0, 80.0), wood));
            furniture.push((Rectangle::new(350.0, 380.0, 200.0, 50.0), dark));
        }
        5 => {
            furniture.push((Rectangle::new(300.0, 120.0, 250.0, 70.0), wood));
            furniture.push((Rectangle::new(650.0, 100.0, 120.0, 60.0), dark));
            furniture.push((Rectangle::new(650.0, 200.0, 120.0, 60.0), dark));
            furniture.push((Rectangle::new(200.0, 400.0, 140.0, 60.0), fabric));
        }
        6 => {
            furniture.push((Rectangle::new(80.0, 90.0, 40.0, 350.0), wood));
            furniture.push((Rectangle::new(780.0, 90.0, 40.0, 350.0), wood));
            furniture.push((Rectangle::new(400.0, 160.0, 80.0, 80.0), metal));
            furniture.push((Rectangle::new(500.0, 380.0, 180.0, 70.0), dark));
        }
        7 => {
            furniture.push((Rectangle::new(280.0, 220.0, 340.0, 140.0), wood));
            furniture.push((Rectangle::new(80.0, 100.0, 40.0, 300.0), dark));
            furniture.push((Rectangle::new(780.0, 100.0, 40.0, 300.0), dark));
        }
        8 => {
            furniture.push((Rectangle::new(500.0, 180.0, 140.0, 140.0), stone));
            furniture.push((Rectangle::new(150.0, 400.0, 60.0, 60.0), fabric));
            furniture.push((Rectangle::new(220.0, 420.0, 60.0, 60.0), fabric));
            furniture.push((Rectangle::new(600.0, 380.0, 150.0, 60.0), wood));
        }
        9 => {
            furniture.push((Rectangle::new(100.0, 100.0, 40.0, 300.0), metal));
            furniture.push((Rectangle::new(650.0, 150.0, 50.0, 50.0), fabric));
            furniture.push((Rectangle::new(650.0, 300.0, 50.0, 50.0), fabric));
            furniture.push((Rectangle::new(300.0, 400.0, 200.0, 60.0), wood));
        }
        10 => {
            furniture.push((Rectangle::new(100.0, 120.0, 250.0, 50.0), wood));
            furniture.push((Rectangle::new(600.0, 150.0, 90.0, 70.0), fabric));
            furniture.push((Rectangle::new(700.0, 150.0, 90.0, 70.0), fabric));
            furniture.push((Rectangle::new(600.0, 250.0, 90.0, 70.0), fabric));
        }
        _ => {
            furniture.push((Rectangle::new(120.0, 120.0, 120.0, 180.0), fabric));
            furniture.push((Rectangle::new(650.0, 100.0, 40.0, 250.0), wood));
            furniture.push((Rectangle::new(650.0, 350.0, 80.0, 80.0), metal));
            furniture.push((Rectangle::new(300.0, 400.0, 160.0, 70.0), wood));
        }
    }

    let mut obstacles: Vec<Rectangle> = Vec::new();
    obstacles.push(Rectangle::new(0.0, 0.0, w, 28.0));
    obstacles.push(Rectangle::new(0.0, 0.0, 28.0, h));
    obstacles.push(Rectangle::new(w - 28.0, 0.0, 28.0, h));
    obstacles.push(Rectangle::new(0.0, h - 28.0, 370.0, 28.0));
    obstacles.push(Rectangle::new(530.0, h - 28.0, w - 530.0, 28.0));
    for (r, _) in &furniture {
        obstacles.push(*r);
    }

    Interior {
        name: b.name.clone(),
        width: w,
        height: h,
        obstacles,
        furniture,
        floor: b.interior_floor,
        wall: b.interior_wall,
        rug: c(92, 40, 40),
        exit: Rectangle::new(370.0, 550.0, 160.0, 70.0),
        spawn: Vector2::new(450.0, 500.0),
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn overlaps(a: Rectangle, b: Rectangle) -> bool {
        a.x < b.x + b.width && a.x + a.width > b.x && a.y < b.y + b.height && a.y + a.height > b.y
    }

    #[test]
    fn player_spawn_is_outside_obstacles() {
        let village = build_village();
        // Deve acompanhar Player::new e o spawn usado em Game::new.
        let footprint = Rectangle::new(1180.0 - 16.0, 770.0 - 18.0, 32.0, 22.0);
        for (i, obstacle) in village.obstacles.iter().enumerate() {
            assert!(
                !overlaps(footprint, *obstacle),
                "spawn do jogador sobrepoe o obstaculo {i}"
            );
        }
    }
}
