use raylib::prelude::*;

const SCR_W: i32 = 1280;
const SCR_H: i32 = 720;
const BOARD_X: f32 = 280.0;
const BOARD_W: f32 = 960.0;
const HAND_Y: f32 = 536.0;
const CARD_W: f32 = 84.0;
const CARD_H: f32 = 112.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Special {
    DrawTwo,
    Destroy,
    BuffRow,
    DoubleRow,
}

impl Special {
    fn name(self) -> &'static str {
        match self {
            Special::DrawTwo => "COMPRAR 2",
            Special::Destroy => "DESTRUIR",
            Special::BuffRow => "+1 FILEIRA",
            Special::DoubleRow => "DUPLICAR",
        }
    }

    fn desc(self) -> &'static str {
        match self {
            Special::DrawTwo => "+2 CARTAS",
            Special::Destroy => "MAIOR INIMIGO",
            Special::BuffRow => "+1 NA FILEIRA",
            Special::DoubleRow => "X2 NA FILEIRA",
        }
    }

    fn color(self) -> Color {
        match self {
            Special::DrawTwo => Color::new(46, 126, 130, 255),
            Special::Destroy => Color::new(160, 58, 52, 255),
            Special::BuffRow => Color::new(178, 140, 46, 255),
            Special::DoubleRow => Color::new(112, 74, 160, 255),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UnitKind {
    Cavaleiro,
    Barbaro,
    Paladino,
    Ladino,
    Feiticeiro,
    Mago,
    Arqueiro,
    Trabuco,
}

impl UnitKind {
    /// Categoria 1 (corpo a corpo) usa valores impares; categoria 2
    /// (combate a distancia) usa valores pares. Assim as duas fileiras
    /// recebem valores equilibrados.
    pub fn for_value(value: i32) -> UnitKind {
        if value.rem_euclid(2) == 1 {
            match (value / 2).rem_euclid(4) {
                0 => UnitKind::Cavaleiro,
                1 => UnitKind::Barbaro,
                2 => UnitKind::Paladino,
                _ => UnitKind::Ladino,
            }
        } else {
            match (value / 2 - 1).rem_euclid(4) {
                0 => UnitKind::Feiticeiro,
                1 => UnitKind::Mago,
                2 => UnitKind::Arqueiro,
                _ => UnitKind::Trabuco,
            }
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            UnitKind::Cavaleiro => "CAVALEIRO",
            UnitKind::Barbaro => "BARBARO",
            UnitKind::Paladino => "PALADINO",
            UnitKind::Ladino => "LADINO",
            UnitKind::Feiticeiro => "FEITICEIRO",
            UnitKind::Mago => "MAGO",
            UnitKind::Arqueiro => "ARQUEIRO",
            UnitKind::Trabuco => "TRABUCO",
        }
    }

    pub fn category(self) -> u8 {
        match self {
            UnitKind::Cavaleiro | UnitKind::Barbaro | UnitKind::Paladino | UnitKind::Ladino => 1,
            _ => 2,
        }
    }

    /// Fileira 0 = corpo a corpo; fileira 1 = distancia.
    pub fn row(self) -> usize {
        (self.category() - 1) as usize
    }

    pub fn color(self) -> Color {
        if self.category() == 1 {
            Color::new(158, 70, 52, 255)
        } else {
            Color::new(58, 96, 150, 255)
        }
    }
}

#[derive(Clone, Copy)]
pub struct Card {
    pub value: i32,
    pub special: Option<Special>,
    pub kind: Option<UnitKind>,
}

impl Card {
    pub fn unit(value: i32) -> Card {
        Card {
            value,
            special: None,
            kind: Some(UnitKind::for_value(value)),
        }
    }

    pub fn special(special: Special) -> Card {
        Card {
            value: 0,
            special: Some(special),
            kind: None,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Played {
    pub value: i32,
    pub special: Option<Special>,
    pub kind: Option<UnitKind>,
}

pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng {
            state: seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407)
                | 1,
        }
    }

    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        (x >> 32) as u32
    }

    pub fn range(&mut self, lo: i32, hi: i32) -> i32 {
        if hi <= lo {
            return lo;
        }
        let span = (hi - lo + 1) as u32;
        lo + (self.next_u32() % span) as i32
    }

    pub fn chance(&mut self, p: f32) -> bool {
        (self.next_u32() as f64 / u32::MAX as f64) < p as f64
    }

    fn shuffle<T>(&mut self, v: &mut [T]) {
        if v.len() < 2 {
            return;
        }
        for i in (1..v.len()).rev() {
            let j = (self.next_u32() as usize) % (i + 1);
            v.swap(i, j);
        }
    }
}

fn make_deck(rng: &mut Rng) -> Vec<Card> {
    let mut deck = Vec::with_capacity(25);
    for _ in 0..17 {
        deck.push(Card::unit(rng.range(1, 15)));
    }
    let specials = [
        Special::DrawTwo,
        Special::Destroy,
        Special::BuffRow,
        Special::DoubleRow,
    ];
    for i in 0..8 {
        deck.push(Card::special(specials[i % 4]));
    }
    rng.shuffle(&mut deck);
    deck
}

pub struct Side {
    pub deck: Vec<Card>,
    pub hand: Vec<Card>,
    pub rows: [Vec<Played>; 2],
    pub passed: bool,
}

impl Side {
    fn new(rng: &mut Rng) -> Side {
        let mut deck = make_deck(rng);
        let mut hand = Vec::new();
        for _ in 0..7 {
            if let Some(c) = deck.pop() {
                hand.push(c);
            }
        }
        Side {
            deck,
            hand,
            rows: [Vec::new(), Vec::new()],
            passed: false,
        }
    }

    pub fn total(&self) -> i32 {
        self.rows
            .iter()
            .flat_map(|r| r.iter())
            .map(|c| c.value)
            .sum()
    }

    fn draw(&mut self, n: usize) {
        for _ in 0..n {
            if let Some(c) = self.deck.pop() {
                self.hand.push(c);
            }
        }
    }

    fn clear_rows(&mut self) {
        self.rows[0].clear();
        self.rows[1].clear();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Playing,
    RoundOver,
    MatchOver,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Victory,
    Defeat,
    Draw,
    Resigned,
}

pub struct Input {
    pub mouse: Vector2,
    pub click: bool,
    pub esc: bool,
    pub pass: bool,
    pub number: Option<usize>,
    pub row_key: Option<usize>,
}

enum Action {
    Play(usize, usize),
    Pass,
}

pub struct CardGame {
    pub player: Side,
    pub opp: Side,
    pub wins_player: i32,
    pub wins_opp: i32,
    pub round: i32,
    pub turn_player: bool,
    pub selected: Option<usize>,
    pub message: String,
    pub phase: Phase,
    pub paused: bool,
    pub opponent_name: String,
    pub round_timer: f32,
    pub round_text: String,
    pub outcome: Option<Outcome>,
    rng: Rng,
    ai_timer: f32,
}

fn row_rect(is_player: bool, row: usize) -> Rectangle {
    let y = if is_player {
        298.0 + row as f32 * 98.0
    } else {
        78.0 + row as f32 * 98.0
    };
    Rectangle::new(BOARD_X, y, BOARD_W, 92.0)
}

fn hand_rect(i: usize, n: usize) -> Rectangle {
    if n == 0 {
        return Rectangle::new(0.0, 0.0, 0.0, 0.0);
    }
    let stride = if n > 1 {
        ((BOARD_W - CARD_W) / (n as f32 - 1.0)).min(96.0)
    } else {
        0.0
    };
    let total = CARD_W + stride * (n as f32 - 1.0);
    let x0 = BOARD_X + (BOARD_W - total) / 2.0;
    Rectangle::new(x0 + i as f32 * stride, HAND_Y, CARD_W, CARD_H)
}

fn played_rect(area: Rectangle, idx: usize, n: usize) -> Rectangle {
    let cw = 56.0;
    let ch = 74.0;
    let stride = if n > 1 {
        ((area.width - 24.0 - cw) / (n as f32 - 1.0))
            .min(cw + 6.0)
            .max(26.0)
    } else {
        cw
    };
    let total = cw + stride * (n.saturating_sub(1)) as f32;
    let x0 = area.x + (area.width - total) / 2.0;
    Rectangle::new(
        x0 + idx as f32 * stride,
        area.y + (area.height - ch) / 2.0,
        cw,
        ch,
    )
}

fn point_in(r: Rectangle, p: Vector2) -> bool {
    p.x >= r.x && p.x <= r.x + r.width && p.y >= r.y && p.y <= r.y + r.height
}

fn btn_desistir() -> Rectangle {
    Rectangle::new(1128.0, 8.0, 140.0, 36.0)
}

fn btn_pass() -> Rectangle {
    Rectangle::new(1070.0, 660.0, 200.0, 44.0)
}

fn btn_return() -> Rectangle {
    Rectangle::new(490.0, 506.0, 300.0, 54.0)
}

fn btn_pause_continue() -> Rectangle {
    Rectangle::new(430.0, 400.0, 420.0, 52.0)
}

fn btn_pause_resign() -> Rectangle {
    Rectangle::new(430.0, 466.0, 420.0, 52.0)
}

fn text_width(text: &str, size: i32) -> i32 {
    text.chars().count() as i32 * (size * 11 / 20)
}

fn draw_centered(d: &mut impl RaylibDraw, text: &str, cx: i32, y: i32, size: i32, color: Color) {
    d.draw_text(text, cx - text_width(text, size) / 2, y, size, color);
}

fn draw_button(d: &mut impl RaylibDraw, r: Rectangle, label: &str, hover: bool, size: i32) {
    let fill = if hover {
        Color::new(86, 66, 36, 255)
    } else {
        Color::new(44, 38, 30, 255)
    };
    let border = if hover {
        Color::new(240, 205, 120, 255)
    } else {
        Color::new(120, 100, 70, 255)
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
        border,
    );
    draw_centered(
        d,
        label,
        (r.x + r.width / 2.0) as i32,
        (r.y + r.height / 2.0) as i32 - size / 2,
        size,
        Color::new(240, 228, 200, 255),
    );
}

impl CardGame {
    pub fn new(opponent_name: &str, seed: u64) -> CardGame {
        let mut rng = Rng::new(seed);
        let player = Side::new(&mut rng);
        let opp = Side::new(&mut rng);
        CardGame {
            player,
            opp,
            wins_player: 0,
            wins_opp: 0,
            round: 1,
            turn_player: true,
            selected: None,
            message: format!(
                "{} aceitou o duelo. Corpo a corpo: fileira 1. Distancia: fileira 2.",
                opponent_name
            ),
            phase: Phase::Playing,
            paused: false,
            opponent_name: opponent_name.to_string(),
            round_timer: 0.0,
            round_text: String::new(),
            outcome: None,
            rng,
            ai_timer: 0.0,
        }
    }

    pub fn update(&mut self, inp: &Input, dt: f32) -> Option<Outcome> {
        if self.phase == Phase::MatchOver {
            if inp.esc || (inp.click && point_in(btn_return(), inp.mouse)) {
                return self.outcome;
            }
            return None;
        }

        if self.paused {
            if inp.click && point_in(btn_pause_continue(), inp.mouse) {
                self.paused = false;
                return None;
            }
            if inp.click && point_in(btn_pause_resign(), inp.mouse) {
                return Some(Outcome::Resigned);
            }
            if inp.esc {
                self.paused = false;
            }
            return None;
        }

        if inp.esc {
            self.paused = true;
            return None;
        }

        if inp.click && point_in(btn_desistir(), inp.mouse) {
            self.paused = true;
            return None;
        }

        if self.phase == Phase::RoundOver {
            self.round_timer -= dt;
            if self.round_timer <= 0.0 {
                self.next_round();
            }
            return None;
        }

        if self.turn_player && !self.player.passed {
            let n = self.player.hand.len();

            if inp.click {
                for i in 0..n {
                    if point_in(hand_rect(i, n), inp.mouse) {
                        self.selected = if self.selected == Some(i) {
                            None
                        } else {
                            Some(i)
                        };
                        break;
                    }
                }
            }

            if let Some(k) = inp.number {
                if k < n {
                    self.selected = Some(k);
                }
            }

            if inp.pass || (inp.click && point_in(btn_pass(), inp.mouse)) {
                self.player_pass();
                return None;
            }

            if let Some(sel) = self.selected {
                let mut target = None;
                if inp.click {
                    for r in 0..2 {
                        if point_in(row_rect(true, r), inp.mouse) {
                            target = Some(r);
                        }
                    }
                }
                if let Some(r) = inp.row_key {
                    target = Some(r);
                }
                if let Some(r) = target {
                    if sel < self.player.hand.len() {
                        self.player_play(sel, r);
                    }
                    return None;
                }
            }
        }

        if !self.turn_player {
            self.ai_timer += dt;
            if self.ai_timer >= 0.8 {
                self.ai_timer = 0.0;
                match self.ai_choose() {
                    Action::Pass => self.ai_pass(),
                    Action::Play(h, r) => {
                        if h < self.opp.hand.len() && self.play_for(false, h, r) {
                            self.post_ai_action();
                        } else {
                            self.ai_pass();
                        }
                    }
                }
            }
        }

        None
    }

    fn play_for(&mut self, is_player: bool, hand_idx: usize, row: usize) -> bool {
        if row > 1 {
            return false;
        }

        let side = if is_player {
            &mut self.player
        } else {
            &mut self.opp
        };
        if hand_idx >= side.hand.len() {
            return false;
        }

        let card = side.hand[hand_idx];
        if let Some(kind) = card.kind {
            if kind.row() != row {
                return false;
            }
        }

        let card = side.hand.remove(hand_idx);
        let v = if card.special.is_none() {
            card.value
        } else {
            0
        };
        side.rows[row].push(Played {
            value: v,
            special: card.special,
            kind: card.kind,
        });

        match card.special {
            Some(Special::DrawTwo) => {
                let s = if is_player {
                    &mut self.player
                } else {
                    &mut self.opp
                };
                s.draw(2);
            }
            Some(Special::Destroy) => {
                let enemy = if is_player {
                    &mut self.opp
                } else {
                    &mut self.player
                };
                let mut best: Option<(usize, usize)> = None;
                let mut best_v = i32::MIN;
                for r in 0..2 {
                    for (i, c) in enemy.rows[r].iter().enumerate() {
                        if c.special.is_none() && c.value > best_v {
                            best_v = c.value;
                            best = Some((r, i));
                        }
                    }
                }
                if let Some((r, i)) = best {
                    enemy.rows[r].remove(i);
                }
            }
            Some(Special::BuffRow) => {
                let s = if is_player {
                    &mut self.player
                } else {
                    &mut self.opp
                };
                for c in s.rows[row].iter_mut() {
                    if c.special.is_none() {
                        c.value += 1;
                    }
                }
            }
            Some(Special::DoubleRow) => {
                let s = if is_player {
                    &mut self.player
                } else {
                    &mut self.opp
                };
                for c in s.rows[row].iter_mut() {
                    if c.special.is_none() {
                        c.value *= 2;
                    }
                }
            }
            None => {}
        }

        true
    }

    fn player_play(&mut self, hand_idx: usize, row: usize) {
        if self.phase != Phase::Playing || !self.turn_player || self.player.passed {
            return;
        }

        let card = self.player.hand.get(hand_idx).copied();
        if let Some(card) = card {
            if let Some(kind) = card.kind {
                if kind.row() != row {
                    self.message = format!(
                        "{} e de categoria {}, so pode ir na fileira {}.",
                        kind.name(),
                        kind.category(),
                        kind.row() + 1
                    );
                    return;
                }
            }
        }

        if self.play_for(true, hand_idx, row) {
            self.selected = None;
            self.post_player_action();
        }
    }

    fn player_pass(&mut self) {
        if self.phase != Phase::Playing || self.player.passed {
            return;
        }
        self.player.passed = true;
        self.selected = None;
        if self.opp.passed {
            self.finish_round();
        } else {
            self.turn_player = false;
            self.ai_timer = 0.0;
        }
    }

    fn ai_pass(&mut self) {
        if self.opp.passed || self.phase != Phase::Playing {
            return;
        }
        self.opp.passed = true;
        if self.player.passed {
            self.finish_round();
        } else {
            self.turn_player = true;
        }
    }

    fn post_player_action(&mut self) {
        if self.player.passed && self.opp.passed {
            self.finish_round();
            return;
        }
        if !self.player.passed && !self.opp.passed {
            self.turn_player = false;
            self.ai_timer = 0.0;
        } else if self.player.passed {
            self.turn_player = false;
            self.ai_timer = 0.0;
        } else {
            self.turn_player = true;
        }
    }

    fn post_ai_action(&mut self) {
        if self.player.passed && self.opp.passed {
            self.finish_round();
            return;
        }
        if !self.player.passed {
            self.turn_player = true;
        } else {
            self.turn_player = false;
            self.ai_timer = 0.0;
        }
    }

    fn finish_round(&mut self) {
        if self.phase != Phase::Playing {
            return;
        }
        let pt = self.player.total();
        let ot = self.opp.total();

        let text;
        if pt > ot {
            self.wins_player += 1;
            text = format!("Rodada {}: voce venceu por {} a {}.", self.round, pt, ot);
        } else if ot > pt {
            self.wins_opp += 1;
            text = format!(
                "Rodada {}: adversario venceu por {} a {}.",
                self.round, ot, pt
            );
        } else {
            text = format!("Rodada {}: empate em {} a {}.", self.round, pt, ot);
        }

        self.round_text = text;
        self.turn_player = false;
        self.phase = Phase::RoundOver;
        self.round_timer = 2.4;
    }

    fn next_round(&mut self) {
        if self.wins_player >= 2 || self.wins_opp >= 2 || self.round >= 3 {
            let out = if self.wins_player > self.wins_opp {
                Outcome::Victory
            } else if self.wins_opp > self.wins_player {
                Outcome::Defeat
            } else {
                Outcome::Draw
            };
            self.outcome = Some(out);
            self.phase = Phase::MatchOver;
            return;
        }

        self.round += 1;
        self.player.clear_rows();
        self.opp.clear_rows();
        self.player.passed = false;
        self.opp.passed = false;
        self.player.draw(3);
        self.opp.draw(3);
        self.turn_player = true;
        self.selected = None;
        self.phase = Phase::Playing;
        self.round_timer = 0.0;
        self.message = format!("Rodada {}. Voce comeca novamente.", self.round);
    }

    fn ai_balance_row(&self) -> usize {
        if self.opp.rows[0].len() <= self.opp.rows[1].len() {
            0
        } else {
            1
        }
    }

    fn ai_best_row(&self) -> usize {
        let s0: i32 = self.opp.rows[0]
            .iter()
            .filter(|c| c.special.is_none())
            .map(|c| c.value)
            .sum();
        let s1: i32 = self.opp.rows[1]
            .iter()
            .filter(|c| c.special.is_none())
            .map(|c| c.value)
            .sum();
        if s0 >= s1 { 0 } else { 1 }
    }

    fn ai_choose(&mut self) -> Action {
        let pt = self.player.total();
        let ot = self.opp.total();

        if self.opp.hand.is_empty() {
            return Action::Pass;
        }
        if self.player.passed && ot > pt {
            return Action::Pass;
        }
        if !self.player.passed
            && ot > pt + 15
            && self.round < 3
            && self.opp.hand.len() < 4
            && self.rng.chance(0.35)
        {
            return Action::Pass;
        }

        let balance_row = self.ai_balance_row();
        let best_row = self.ai_best_row();

        if self
            .player
            .rows
            .iter()
            .any(|r| r.iter().any(|c| c.special.is_none() && c.value >= 8))
        {
            if let Some(idx) = self
                .opp
                .hand
                .iter()
                .position(|c| c.special == Some(Special::Destroy))
            {
                return Action::Play(idx, balance_row);
            }
        }

        if let Some(idx) = self
            .opp
            .hand
            .iter()
            .position(|c| c.special == Some(Special::DoubleRow))
        {
            let best_sum: i32 = self.opp.rows[best_row]
                .iter()
                .filter(|c| c.special.is_none())
                .map(|c| c.value)
                .sum();
            if best_sum >= 12 {
                return Action::Play(idx, best_row);
            }
        }

        if let Some(idx) = self
            .opp
            .hand
            .iter()
            .position(|c| c.special == Some(Special::BuffRow))
        {
            let count = self.opp.rows[best_row]
                .iter()
                .filter(|c| c.special.is_none())
                .count();
            if count >= 2 {
                return Action::Play(idx, best_row);
            }
        }

        if self.opp.hand.len() <= 3 {
            if let Some(idx) = self
                .opp
                .hand
                .iter()
                .position(|c| c.special == Some(Special::DrawTwo))
            {
                return Action::Play(idx, balance_row);
            }
        }

        let mut best: Option<(usize, i32)> = None;
        for (i, c) in self.opp.hand.iter().enumerate() {
            if c.special.is_none() && best.map_or(true, |(_, v)| c.value > v) {
                best = Some((i, c.value));
            }
        }
        if let Some((idx, _)) = best {
            let row = self.opp.hand[idx]
                .kind
                .map_or(balance_row, |kind| kind.row());
            return Action::Play(idx, row);
        }

        if let Some(idx) = self
            .opp
            .hand
            .iter()
            .position(|c| c.special == Some(Special::DrawTwo))
        {
            return Action::Play(idx, balance_row);
        }

        for (i, c) in self.opp.hand.iter().enumerate() {
            if let Some(kind) = c.kind {
                return Action::Play(i, kind.row());
            }
        }

        if self.opp.hand.is_empty() {
            Action::Pass
        } else {
            Action::Play(0, balance_row)
        }
    }

    pub fn draw(&self, d: &mut impl RaylibDraw, mouse: Vector2) {
        d.clear_background(Color::new(8, 20, 14, 255));
        d.draw_rectangle(0, 0, SCR_W, SCR_H, Color::new(16, 54, 36, 255));

        let mut yy = 0;
        while yy < SCR_H {
            d.draw_rectangle(0, yy, SCR_W, 1, Color::new(22, 66, 44, 255));
            yy += 28;
        }

        // Header
        d.draw_rectangle(0, 0, SCR_W, 52, Color::new(8, 18, 14, 255));
        d.draw_rectangle(0, 52, SCR_W, 2, Color::new(180, 150, 80, 255));
        d.draw_text(
            "DUELO DE CARTAS",
            20,
            13,
            26,
            Color::new(235, 210, 150, 255),
        );
        d.draw_text(
            &format!("RODADA {}/3", self.round),
            300,
            19,
            18,
            Color::new(180, 200, 180, 255),
        );
        d.draw_text(
            &format!("RODADAS: {} x {}", self.wins_player, self.wins_opp),
            470,
            19,
            18,
            Color::new(220, 220, 200, 255),
        );
        draw_button(
            d,
            btn_desistir(),
            "DESISTIR",
            point_in(btn_desistir(), mouse),
            16,
        );

        // Score panel
        let panel = Rectangle::new(8.0, 64.0, 196.0, 440.0);
        d.draw_rectangle(11, 68, 196, 440, Color::new(0, 0, 0, 80));
        d.draw_rectangle(
            panel.x as i32,
            panel.y as i32,
            panel.width as i32,
            panel.height as i32,
            Color::new(20, 28, 22, 240),
        );
        d.draw_rectangle_lines(
            panel.x as i32,
            panel.y as i32,
            panel.width as i32,
            panel.height as i32,
            Color::new(120, 110, 70, 255),
        );

        draw_centered(d, "PLACAR", 106, 78, 22, Color::new(235, 210, 150, 255));
        d.draw_text("VOCE", 24, 122, 16, Color::new(170, 180, 160, 255));
        d.draw_text(
            &format!("{}", self.player.total()),
            24,
            142,
            46,
            Color::new(140, 210, 140, 255),
        );
        d.draw_text("ADVERSARIO", 24, 214, 16, Color::new(180, 160, 150, 255));
        d.draw_text(
            &format!("{}", self.opp.total()),
            24,
            234,
            46,
            Color::new(220, 130, 110, 255),
        );

        d.draw_line(24, 304, 188, 304, Color::new(80, 84, 70, 255));
        d.draw_text(
            &self.opponent_name,
            24,
            312,
            16,
            Color::new(230, 224, 200, 255),
        );
        d.draw_text("RODADAS", 24, 342, 14, Color::new(150, 160, 140, 255));

        d.draw_text("V", 24, 364, 14, Color::new(150, 170, 150, 255));
        for i in 0..3 {
            let x = 48 + i * 26;
            let fill = if (i as i32) < self.wins_player {
                Color::new(120, 200, 120, 255)
            } else {
                Color::new(44, 54, 44, 255)
            };
            d.draw_circle(x, 370, 7.0, fill);
        }
        d.draw_text("A", 24, 390, 14, Color::new(170, 150, 150, 255));
        for i in 0..3 {
            let x = 48 + i * 26;
            let fill = if (i as i32) < self.wins_opp {
                Color::new(210, 120, 100, 255)
            } else {
                Color::new(54, 44, 44, 255)
            };
            d.draw_circle(x, 396, 7.0, fill);
        }

        d.draw_line(24, 416, 188, 416, Color::new(80, 84, 70, 255));
        d.draw_text(
            &format!("Seu baralho: {}", self.player.deck.len()),
            24,
            426,
            13,
            Color::new(170, 180, 160, 255),
        );
        d.draw_text(
            &format!("Sua mao: {}", self.player.hand.len()),
            24,
            446,
            13,
            Color::new(170, 180, 160, 255),
        );
        d.draw_text(
            &format!("Baralho adv: {}", self.opp.deck.len()),
            24,
            466,
            13,
            Color::new(180, 160, 150, 255),
        );
        d.draw_text(
            &format!("Mao adv: {}", self.opp.hand.len()),
            24,
            486,
            13,
            Color::new(180, 160, 150, 255),
        );

        // Board
        for side in 0..2 {
            let is_player = side == 1;
            for r in 0..2 {
                let rr = row_rect(is_player, r);
                let fill = if is_player {
                    Color::new(28, 62, 44, 210)
                } else {
                    Color::new(56, 30, 30, 200)
                };
                d.draw_rectangle(
                    rr.x as i32,
                    rr.y as i32,
                    rr.width as i32,
                    rr.height as i32,
                    fill,
                );
                let highlight =
                    is_player && self.turn_player && !self.player.passed && self.selected.is_some();
                let valid_row = match self.selected {
                    Some(i) if is_player => self
                        .player
                        .hand
                        .get(i)
                        .map_or(true, |c| c.kind.map_or(true, |k| k.row() == r)),
                    _ => true,
                };
                let border = if highlight && valid_row {
                    Color::new(240, 200, 90, 220)
                } else if highlight {
                    Color::new(70, 80, 70, 110)
                } else {
                    Color::new(90, 120, 90, 120)
                };
                d.draw_rectangle_lines(
                    rr.x as i32,
                    rr.y as i32,
                    rr.width as i32,
                    rr.height as i32,
                    border,
                );

                let cat_color = if r == 0 {
                    UnitKind::Cavaleiro.color()
                } else {
                    UnitKind::Feiticeiro.color()
                };
                d.draw_rectangle(rr.x as i32, rr.y as i32, 4, rr.height as i32, cat_color);

                let side_ref = if is_player { &self.player } else { &self.opp };
                let force: i32 = side_ref.rows[r].iter().map(|c| c.value).sum();
                d.draw_text(
                    &format!("{}", force),
                    (rr.x + 10.0) as i32,
                    (rr.y + 6.0) as i32,
                    16,
                    Color::new(220, 220, 180, 160),
                );

                let tag = if r == 0 { "CORPO A CORPO" } else { "DISTANCIA" };
                d.draw_text(
                    tag,
                    (rr.x + rr.width - 8.0 - text_width(tag, 10) as f32) as i32,
                    (rr.y + 7.0) as i32,
                    10,
                    Color::new(220, 220, 190, 120),
                );

                let cards = &side_ref.rows[r];
                for (i, card) in cards.iter().enumerate() {
                    let cr = played_rect(rr, i, cards.len());
                    draw_played(d, cr, *card);
                }
            }
        }

        d.draw_text("ADV 1", 214, 108, 14, Color::new(150, 150, 140, 180));
        d.draw_text("ADV 2", 214, 206, 14, Color::new(150, 150, 140, 180));
        d.draw_text("SUA 1", 214, 328, 14, Color::new(150, 170, 150, 180));
        d.draw_text("SUA 2", 214, 426, 14, Color::new(150, 170, 150, 180));

        // Status
        let status = if self.phase == Phase::RoundOver {
            self.round_text.clone()
        } else if self.player.passed {
            "VOCE PASSOU - AGUARDANDO O ADVERSARIO".to_string()
        } else if self.turn_player {
            "SUA VEZ - ESCOLHA UMA CARTA E A FILEIRA CERTA".to_string()
        } else {
            "VEZ DO ADVERSARIO...".to_string()
        };
        let status_color = if self.turn_player {
            Color::new(240, 220, 150, 255)
        } else {
            Color::new(190, 190, 180, 255)
        };
        draw_centered(d, &status, 760, 274, 17, status_color);

        // Hand
        d.draw_text("SUA MAO", 214, 536, 16, Color::new(160, 170, 150, 220));
        let n = self.player.hand.len();
        for i in 0..n {
            if self.selected == Some(i) {
                continue;
            }
            let base = hand_rect(i, n);
            let hover = point_in(base, mouse);
            draw_hand_card(d, base, self.player.hand[i], false, hover);
        }
        if let Some(i) = self.selected {
            if i < n {
                let base = hand_rect(i, n);
                let hover = point_in(base, mouse);
                let raised = Rectangle::new(base.x, base.y - 12.0, base.width, base.height);
                draw_hand_card(d, raised, self.player.hand[i], true, hover);
            }
        }
        if n == 0 {
            draw_centered(
                d,
                "Sua mao esta vazia. Passe a rodada.",
                760,
                580,
                20,
                Color::new(200, 200, 180, 220),
            );
        }

        if !self.message.is_empty() {
            draw_centered(
                d,
                &self.message,
                760,
                514,
                14,
                Color::new(190, 205, 180, 200),
            );
        }

        if self.player.passed {
            d.draw_rectangle(1070, 660, 200, 44, Color::new(44, 40, 34, 255));
            d.draw_rectangle_lines(1070, 660, 200, 44, Color::new(90, 84, 70, 255));
            draw_centered(
                d,
                "VOCE PASSOU",
                1170,
                673,
                16,
                Color::new(150, 145, 130, 255),
            );
        } else {
            draw_button(
                d,
                btn_pass(),
                "PASSAR RODADA (P)",
                point_in(btn_pass(), mouse),
                16,
            );
        }

        // Overlays
        if self.phase == Phase::RoundOver {
            d.draw_rectangle(0, 0, SCR_W, SCR_H, Color::new(0, 0, 0, 140));
            d.draw_rectangle(360, 250, 560, 170, Color::new(20, 26, 20, 245));
            d.draw_rectangle_lines(360, 250, 560, 170, Color::new(200, 170, 90, 255));
            draw_centered(
                d,
                &self.round_text,
                640,
                286,
                22,
                Color::new(240, 228, 190, 255),
            );
            let next = if self.wins_player >= 2 || self.wins_opp >= 2 || self.round >= 3 {
                "Calculando o resultado final..."
            } else {
                "Preparando a proxima rodada..."
            };
            draw_centered(d, next, 640, 340, 18, Color::new(190, 190, 170, 255));
        }

        if self.phase == Phase::MatchOver {
            let out = self.outcome.unwrap_or(Outcome::Draw);
            d.draw_rectangle(0, 0, SCR_W, SCR_H, Color::new(0, 0, 0, 190));
            d.draw_rectangle(340, 140, 600, 440, Color::new(22, 26, 20, 250));
            d.draw_rectangle_lines(340, 140, 600, 440, Color::new(210, 180, 100, 255));

            let (label, label_color) = match out {
                Outcome::Victory => ("VITORIA", Color::new(140, 230, 140, 255)),
                Outcome::Defeat => ("DERROTA", Color::new(230, 120, 100, 255)),
                Outcome::Draw => ("EMPATE", Color::new(230, 210, 130, 255)),
                Outcome::Resigned => ("DESISTENCIA", Color::new(200, 170, 140, 255)),
            };
            draw_centered(d, label, 640, 210, 54, label_color);
            draw_centered(
                d,
                &format!("RODADAS: {} x {}", self.wins_player, self.wins_opp),
                640,
                300,
                28,
                Color::new(240, 230, 200, 255),
            );
            draw_centered(
                d,
                "O duelo chegou ao fim.",
                640,
                352,
                20,
                Color::new(180, 185, 170, 255),
            );
            draw_button(
                d,
                btn_return(),
                "VOLTAR A VILA",
                point_in(btn_return(), mouse),
                20,
            );
            draw_centered(
                d,
                "ESC tambem retorna",
                640,
                574,
                14,
                Color::new(150, 155, 140, 200),
            );
        }

        if self.paused {
            d.draw_rectangle(0, 0, SCR_W, SCR_H, Color::new(0, 0, 0, 180));
            d.draw_rectangle(340, 250, 600, 300, Color::new(22, 26, 20, 250));
            d.draw_rectangle_lines(340, 250, 600, 300, Color::new(210, 180, 100, 255));
            draw_centered(
                d,
                "PARTIDA PAUSADA",
                640,
                284,
                34,
                Color::new(240, 220, 160, 255),
            );
            draw_centered(
                d,
                "Deseja continuar ou desistir?",
                640,
                334,
                20,
                Color::new(190, 195, 180, 255),
            );
            draw_button(
                d,
                btn_pause_continue(),
                "CONTINUAR",
                point_in(btn_pause_continue(), mouse),
                20,
            );
            draw_button(
                d,
                btn_pause_resign(),
                "DESISTIR DA PARTIDA",
                point_in(btn_pause_resign(), mouse),
                18,
            );
            draw_centered(
                d,
                "ESC retoma a partida",
                640,
                528,
                14,
                Color::new(150, 155, 140, 200),
            );
        }
    }
}

fn draw_played(d: &mut impl RaylibDraw, r: Rectangle, card: Played) {
    let border = Color::new(30, 24, 18, 255);
    match card.special {
        None => {
            let kind = card.kind.unwrap_or_else(|| UnitKind::for_value(card.value));
            let bg = Color::new(226, 212, 180, 255);
            let accent = kind.color();
            d.draw_rectangle(
                r.x as i32 + 3,
                r.y as i32 + 4,
                r.width as i32,
                r.height as i32,
                Color::new(0, 0, 0, 70),
            );
            d.draw_rectangle(r.x as i32, r.y as i32, r.width as i32, r.height as i32, bg);
            d.draw_rectangle(r.x as i32, r.y as i32, r.width as i32, 14, accent);
            d.draw_rectangle_lines(
                r.x as i32,
                r.y as i32,
                r.width as i32,
                r.height as i32,
                border,
            );
            draw_centered(
                d,
                &format!("{}", card.value),
                (r.x + r.width / 2.0) as i32,
                (r.y + 16.0) as i32,
                22,
                Color::new(50, 40, 30, 255),
            );
            draw_centered(
                d,
                kind.name(),
                (r.x + r.width / 2.0) as i32,
                (r.y + 46.0) as i32,
                8,
                Color::new(60, 48, 36, 255),
            );
        }
        Some(sp) => {
            let bg = Color::new(38, 32, 28, 255);
            let accent = sp.color();
            d.draw_rectangle(
                r.x as i32 + 3,
                r.y as i32 + 4,
                r.width as i32,
                r.height as i32,
                Color::new(0, 0, 0, 70),
            );
            d.draw_rectangle(r.x as i32, r.y as i32, r.width as i32, r.height as i32, bg);
            d.draw_rectangle(r.x as i32, r.y as i32, r.width as i32, 14, accent);
            d.draw_rectangle_lines(
                r.x as i32,
                r.y as i32,
                r.width as i32,
                r.height as i32,
                border,
            );
            let tag = match sp {
                Special::DrawTwo => "+2",
                Special::Destroy => "X",
                Special::BuffRow => "+1",
                Special::DoubleRow => "x2",
            };
            draw_centered(
                d,
                tag,
                (r.x + r.width / 2.0) as i32,
                (r.y + 24.0) as i32,
                20,
                accent,
            );
        }
    }
}

fn draw_hand_card(d: &mut impl RaylibDraw, r: Rectangle, card: Card, selected: bool, hover: bool) {
    let kind = card.kind.or_else(|| {
        if card.special.is_none() {
            Some(UnitKind::for_value(card.value))
        } else {
            None
        }
    });
    let (bg, accent) = match card.special {
        Some(sp) => (Color::new(34, 30, 26, 255), sp.color()),
        None => (
            Color::new(232, 220, 190, 255),
            kind.map_or(Color::new(120, 110, 90, 255), |k| k.color()),
        ),
    };

    d.draw_rectangle(
        r.x as i32 + 4,
        r.y as i32 + 6,
        r.width as i32,
        r.height as i32,
        Color::new(0, 0, 0, 90),
    );
    d.draw_rectangle(r.x as i32, r.y as i32, r.width as i32, r.height as i32, bg);
    d.draw_rectangle(r.x as i32, r.y as i32, r.width as i32, 20, accent);

    let border = if selected {
        Color::new(255, 214, 90, 255)
    } else if hover {
        Color::new(250, 240, 210, 255)
    } else {
        Color::new(70, 60, 46, 255)
    };
    d.draw_rectangle_lines(
        r.x as i32,
        r.y as i32,
        r.width as i32,
        r.height as i32,
        border,
    );
    if selected {
        d.draw_rectangle_lines(
            r.x as i32 - 2,
            r.y as i32 - 2,
            r.width as i32 + 4,
            r.height as i32 + 4,
            Color::new(255, 214, 90, 120),
        );
    }

    match card.special {
        None => {
            let v = format!("{}", card.value);
            if let Some(kind) = kind {
                draw_centered(
                    d,
                    kind.name(),
                    (r.x + r.width / 2.0) as i32,
                    (r.y + 22.0) as i32,
                    10,
                    Color::new(60, 48, 36, 255),
                );
            }
            draw_centered(
                d,
                &v,
                (r.x + r.width / 2.0) as i32,
                (r.y + 36.0) as i32,
                36,
                Color::new(50, 40, 30, 255),
            );
        }
        Some(sp) => {
            draw_centered(
                d,
                sp.name(),
                (r.x + r.width / 2.0) as i32,
                (r.y + 32.0) as i32,
                12,
                accent,
            );
            draw_centered(
                d,
                sp.desc(),
                (r.x + r.width / 2.0) as i32,
                (r.y + 70.0) as i32,
                10,
                Color::new(220, 210, 190, 255),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deck_has_25_cards() {
        let mut rng = Rng::new(7);
        let deck = make_deck(&mut rng);
        assert_eq!(deck.len(), 25);
        assert_eq!(deck.iter().filter(|c| c.special.is_some()).count(), 8);
    }

    #[test]
    fn initial_hand_has_7_cards() {
        let g = CardGame::new("Teste", 99);
        assert_eq!(g.player.hand.len(), 7);
        assert_eq!(g.opp.hand.len(), 7);
        assert_eq!(g.player.deck.len(), 18);
        assert_eq!(g.opp.deck.len(), 18);
    }

    #[test]
    fn buff_and_double_apply_to_row() {
        let mut g = CardGame::new("Teste", 1);
        g.player.rows[0].clear();
        g.player.rows[0].push(Played {
            value: 5,
            special: None,
            kind: Some(UnitKind::for_value(5)),
        });
        g.player.hand.clear();
        g.player.hand.push(Card::special(Special::BuffRow));
        assert!(g.play_for(true, 0, 0));
        let units: Vec<i32> = g.player.rows[0]
            .iter()
            .filter(|c| c.special.is_none())
            .map(|c| c.value)
            .collect();
        assert_eq!(units, vec![6]);

        g.player.rows[0].push(Played {
            value: 7,
            special: None,
            kind: Some(UnitKind::for_value(7)),
        });
        g.player.hand.clear();
        g.player.hand.push(Card::special(Special::DoubleRow));
        assert!(g.play_for(true, 0, 0));
        let units: Vec<i32> = g.player.rows[0]
            .iter()
            .filter(|c| c.special.is_none())
            .map(|c| c.value)
            .collect();
        assert_eq!(units, vec![12, 14]);
    }

    #[test]
    fn destroy_removes_strongest_enemy() {
        let mut g = CardGame::new("Teste", 3);
        g.opp.rows[1].push(Played {
            value: 14,
            special: None,
            kind: Some(UnitKind::for_value(14)),
        });
        g.opp.rows[0].push(Played {
            value: 9,
            special: None,
            kind: Some(UnitKind::for_value(9)),
        });
        g.player.hand.clear();
        g.player.hand.push(Card::special(Special::Destroy));
        assert!(g.play_for(true, 0, 0));
        assert_eq!(g.opp.rows[1].len(), 0);
        assert_eq!(g.opp.total(), 9);
    }

    #[test]
    fn numeric_cards_follow_their_category() {
        let mut rng = Rng::new(11);
        let deck = make_deck(&mut rng);
        for c in deck.iter().filter(|c| c.special.is_none()) {
            let kind = c.kind.expect("carta numerica tem categoria");
            let expected = if c.value % 2 == 1 { 1 } else { 2 };
            assert_eq!(kind.category(), expected);
            assert_eq!(kind.row(), (expected - 1) as usize);
        }
    }

    #[test]
    fn melee_and_ranged_only_play_in_their_row() {
        let mut g = CardGame::new("Teste", 5);
        g.player.rows[0].clear();
        g.player.rows[1].clear();

        g.player.hand.clear();
        g.player.hand.push(Card::unit(5));
        assert!(!g.play_for(true, 0, 1));
        assert_eq!(g.player.hand.len(), 1);
        assert!(g.play_for(true, 0, 0));

        g.player.hand.clear();
        g.player.hand.push(Card::unit(6));
        assert!(!g.play_for(true, 0, 0));
        assert_eq!(g.player.hand.len(), 1);
        assert!(g.play_for(true, 0, 1));
    }

    #[test]
    fn specials_play_in_any_row() {
        let mut g = CardGame::new("Teste", 6);
        g.player.hand.clear();
        g.player.hand.push(Card::special(Special::DrawTwo));
        assert!(g.play_for(true, 0, 1));
        assert_eq!(g.player.rows[1].len(), 1);
    }
}
