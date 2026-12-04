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
        rect: Rectangle::new(x, y, 220.0, 180.0),
        door: Rectangle::new(x + 70.0, y + 162.0, 80.0, 74.0),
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
        240.0,
        220.0,
        c(128, 64, 44),
        c(196, 160, 116),
        c(96, 64, 44),
        c(140, 108, 78),
        c(120, 82, 54),
    ));
    buildings.push(make(
        "Ferraria Brasa",
        760.0,
        180.0,
        c(74, 74, 88),
        c(160, 156, 148),
        c(72, 70, 68),
        c(102, 100, 96),
        c(96, 96, 104),
    ));
    buildings.push(make(
        "Biblioteca",
        1320.0,
        180.0,
        c(60, 88, 124),
        c(188, 176, 150),
        c(92, 78, 60),
        c(110, 96, 76),
        c(104, 82, 58),
    ));
    buildings.push(make(
        "Templo",
        1880.0,
        220.0,
        c(140, 128, 100),
        c(220, 208, 180),
        c(104, 96, 82),
        c(150, 140, 120),
        c(128, 112, 88),
    ));
    buildings.push(make(
        "Mercado",
        200.0,
        700.0,
        c(168, 118, 58),
        c(206, 184, 140),
        c(112, 88, 60),
        c(130, 104, 72),
        c(140, 108, 70),
    ));
    buildings.push(make(
        "Prefeitura",
        200.0,
        1180.0,
        c(78, 104, 84),
        c(190, 192, 176),
        c(84, 84, 76),
        c(112, 116, 104),
        c(96, 96, 86),
    ));
    buildings.push(make(
        "Alquimista",
        1900.0,
        700.0,
        c(104, 64, 128),
        c(176, 160, 188),
        c(78, 66, 88),
        c(104, 88, 116),
        c(90, 74, 110),
    ));
    buildings.push(make(
        "Guilda dos Cartistas",
        1900.0,
        1180.0,
        c(136, 106, 46),
        c(208, 190, 148),
        c(96, 72, 48),
        c(120, 94, 64),
        c(126, 92, 52),
    ));
    buildings.push(make(
        "Moinho",
        760.0,
        1420.0,
        c(116, 98, 76),
        c(196, 178, 146),
        c(102, 84, 64),
        c(126, 106, 82),
        c(140, 120, 88),
    ));
    buildings.push(make(
        "Quartel",
        1320.0,
        1420.0,
        c(96, 78, 66),
        c(176, 164, 146),
        c(82, 76, 68),
        c(104, 98, 88),
        c(92, 86, 78),
    ));
    buildings.push(make(
        "Estabulo",
        600.0,
        760.0,
        c(124, 88, 58),
        c(180, 154, 116),
        c(106, 88, 64),
        c(128, 108, 82),
        c(146, 118, 76),
    ));
    buildings.push(make(
        "Cabana do Sabio",
        1540.0,
        760.0,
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

    let fountain = Rectangle::new(1128.0, 828.0, 144.0, 144.0);
    obstacles.push(fountain);

    let trees = vec![
        (Vector2::new(90.0, 100.0), 56.0),
        (Vector2::new(420.0, 90.0), 52.0),
        (Vector2::new(1090.0, 100.0), 58.0),
        (Vector2::new(1640.0, 90.0), 50.0),
        (Vector2::new(2320.0, 110.0), 56.0),
        (Vector2::new(90.0, 600.0), 54.0),
        (Vector2::new(2320.0, 620.0), 52.0),
        (Vector2::new(90.0, 1000.0), 56.0),
        (Vector2::new(2320.0, 1000.0), 54.0),
        (Vector2::new(90.0, 1600.0), 52.0),
        (Vector2::new(2320.0, 1620.0), 56.0),
        (Vector2::new(420.0, 1660.0), 54.0),
        (Vector2::new(1050.0, 1700.0), 50.0),
        (Vector2::new(1800.0, 1680.0), 56.0),
        (Vector2::new(2300.0, 1350.0), 52.0),
    ];
    for (p, _) in &trees {
        obstacles.push(Rectangle::new(p.x - 16.0, p.y - 10.0, 32.0, 24.0));
    }

    Village {
        width: 2400.0,
        height: 1800.0,
        buildings,
        obstacles,
        trees,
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
