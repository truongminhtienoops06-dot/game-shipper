mod art;
mod input;
mod model;
mod ui;

use macroquad::prelude::{clear_background, get_time, is_key_pressed, next_frame, Color, Conf, KeyCode, WHITE};
use input::{Event, Pointer};
use model::{Area, Kind, Level, Outcome, Point, DOG_HOME, TI_HOME};
use ui::*;

const PLAY: Area = Area::new(35.0, 590.0, 362.0, 62.0);
const CHOOSE: Area = Area::new(35.0, 667.0, 362.0, 51.0);
const BACK: Area = Area::new(18.0, 18.0, 49.0, 45.0);
const HINT: Area = Area::new(18.0, 688.0, 193.0, 57.0);
const RETRY: Area = Area::new(222.0, 688.0, 192.0, 57.0);
const WIN_SELECT: Area = Area::new(48.0, 450.0, 336.0, 57.0);
const WIN_RETRY: Area = Area::new(48.0, 520.0, 336.0, 54.0);

const TITLES: [&str; 5] = ["Cún giữ cổng", "Khách ngủ say", "Đường ngập",
    "Bảo vệ khó tính", "Ly hết đá"];
const SUBTITLES: [&str; 5] = ["Đơn 01", "Đang phát triển", "Đang phát triển",
    "Đang phát triển", "Đang phát triển"];

fn level_card(i: usize) -> Area { Area::new(18.0,154.0+i as f32*113.0,396.0,95.0) }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen { Menu, Select, Play, Won }

struct Game {
    screen: Screen,
    level: Level,
    hint: bool,
    reaction: Option<(&'static str, f32)>,
    won_at: Option<f32>,
    completed: bool, // Tiến độ tạm tính trong phiên chơi.
}

impl Game {
    fn new() -> Self {
        Self { screen: Screen::Menu, level: Level::one(), hint: false,
               reaction: None, won_at: None, completed: false }
    }
    fn start(&mut self) {
        self.level = Level::one();
        self.hint = false;
        self.reaction = None;
        self.won_at = None;
        self.screen = Screen::Play;
    }
    fn back(&mut self) {
        self.level.cancel();
        self.screen = match self.screen {
            Screen::Menu => Screen::Menu,
            Screen::Select => Screen::Menu,
            Screen::Play | Screen::Won => Screen::Select,
        };
    }
    fn outcome(&mut self, result: Outcome, now: f32) {
        match result {
            Outcome::None => {},
            Outcome::Wrong(msg) => { self.reaction = Some((msg, now)); self.hint = false; },
            Outcome::Won => {
                self.won_at = Some(now);
                self.reaction = None;
                self.hint = false;
                self.completed = true;
            }
        }
    }
    fn handle(&mut self, event: Event, now: f32) {
        match self.screen {
            Screen::Menu => {
                if let Event::Down(p) = event {
                    if PLAY.contains(p) { self.start(); }
                    else if CHOOSE.contains(p) { self.screen = Screen::Select; }
                }
            }
            Screen::Select => {
                if let Event::Down(p) = event {
                    if BACK.contains(p) { self.back(); }
                    else if level_card(0).contains(p) { self.start(); }
                    // Màn 2–5 chỉ liệt kê; không mở trước khi duyệt màn 1.
                }
            }
            Screen::Play => {
                if self.level.won { return; }
                let result = match event {
                    Event::Down(p) => {
                        if BACK.contains(p) { self.back(); return; }
                        if HINT.contains(p) {
                            self.hint = !self.hint;
                            self.reaction = None;
                            return;
                        }
                        if RETRY.contains(p) { self.start(); return; }
                        self.level.press(p)
                    }
                    Event::Move(p) => { self.level.move_to(p); Outcome::None }
                    Event::Up(p) => self.level.release(p),
                    Event::Cancel => { self.level.cancel(); Outcome::None }
                };
                self.outcome(result, now);
            }
            Screen::Won => {
                if let Event::Down(p) = event {
                    if WIN_SELECT.contains(p) { self.screen = Screen::Select; }
                    else if WIN_RETRY.contains(p) { self.start(); }
                }
            }
        }
    }
    fn update(&mut self, now: f32) {
        if let Some(t) = self.won_at {
            if self.screen == Screen::Play && now - t >= 1.65 {
                self.screen = Screen::Won;
            }
        }
        if let Some((_, t)) = self.reaction {
            if now-t > 3.2 { self.reaction = None; }
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Shipper Lầy Lội".to_owned(),
        window_width: 432, window_height: 768,
        high_dpi: true, window_resizable: true,
        ..Default::default()
    }
}

fn back_button(c: &Canvas) {
    c.panel(BACK, CREAM,12.0);
    c.line(46.0,30.0,34.0,40.5,4.0,INK);
    c.line(34.0,40.5,46.0,51.0,4.0,INK);
}

fn draw_menu(c: &Canvas, now: f32) {
    c.rounded(Area::new(116.0,39.0,200.0,31.0),15.0,MINT);
    c.centered("GIAO HÀNG BÁ ĐẠO",216.0,60.0,13.0,GREEN,true);
    c.centered("SHIPPER",216.0,139.0,58.0,GREEN,true);
    c.centered("LẦY LỘI",216.0,205.0,65.0,ORANGE,true);
    c.centered("Một ly trà sữa, cả trời rắc rối!",216.0,245.0,18.0,INK,false);

    c.panel(Area::new(26.0,280.0,380.0,275.0),SKY,25.0);
    c.circle(214.0,415.0,109.0,YELLOW);
    c.rounded(Area::new(43.0,483.0,346.0,49.0),24.0,MINT);
    art::ti(c,Point::new(149.0,413.0),true,0.0,1.45);
    art::tea(c,Point::new(212.0,421.0));
    art::dog(c,Point::new(300.0,477.0),true,now,0.0);
    art::slipper(c,Point::new(267.0,523.0),false);
    art::speech(c,228.0,301.0,147.0,"Gâu! Có dép ko?");
    c.button(PLAY,"Chơi ngay",GREEN,WHITE);
    c.button(CHOOSE,"Chọn màn",CREAM,INK);
    c.centered("Phiên bản 0.1 • Chơi offline",216.0,750.0,12.0,MUTED,false);
}

fn draw_select(c: &Canvas, game: &Game) {
    back_button(c);
    c.centered("Chọn màn",216.0,57.0,26.0,INK,true);
    c.label("Các đơn của Tí",18.0,111.0,28.0,INK,true);
    c.label("Chọn đơn để giao trà sữa.",18.0,137.0,16.0,MUTED,false);
    for i in 0..5 {
        let a=level_card(i);
        c.panel(a,if i==0 { CREAM } else { Color::new(0.94,0.92,0.85,1.0) },17.0);
        c.rounded(Area::new(30.0,a.y+15.0,64.0,65.0),14.0,
                   if i==0 { YELLOW } else { MINT });
        c.centered(&format!("{:02}",i+1),62.0,a.y+56.0,27.0,GREEN,true);
        c.label(TITLES[i],110.0,a.y+39.0,21.0,INK,true);
        let subtitle=if i==0 && game.completed { "Đã giao trong phiên này!" } else { SUBTITLES[i] };
        c.label(subtitle,110.0,a.y+65.0,15.0,MUTED,false);
        if i==0 {
            c.circle(380.0,a.y+47.0,18.0,GREEN);
            if game.completed {
                c.line(372.0,a.y+47.0,378.0,a.y+53.0,3.0,WHITE);
                c.line(378.0,a.y+53.0,389.0,a.y+41.0,3.0,WHITE);
            } else {
                c.triangle((375.0,a.y+37.0),(375.0,a.y+57.0),(389.0,a.y+47.0),WHITE);
            }
        } else {
            c.rounded(Area::new(371.0,a.y+44.0,19.0,17.0),4.0,MUTED);
            c.circle(380.5,a.y+41.0,8.0,MUTED);
            c.circle(380.5,a.y+41.0,4.0,PAPER);
        }
    }
}

fn draw_object(c: &Canvas, game: &Game, i: usize, now: f32, shake: f32) {
    let o=&game.level.objects[i];
    let mut pos=o.pos;
    let elapsed=game.won_at.map(|t| now-t).unwrap_or(0.0);
    let won=game.level.won;
    let dog_move=(elapsed/0.65).clamp(0.0,1.0);
    let ti_move=((elapsed-0.55)/0.75).clamp(0.0,1.0);
    let ti_pos=TI_HOME.lerp(Point::new(289.0,354.0),ti_move);
    let dragged=game.level.dragged()==Some(i);
    match o.kind {
        Kind::Gate => art::gate(c,pos,won && elapsed>0.60),
        Kind::Ti => art::ti(c,if won { ti_pos } else {pos},won,shake,1.0),
        Kind::Dog => {
            if won {
                let slip=game.level.position(Kind::Slipper);
                pos=DOG_HOME.lerp(Point::new(slip.x+25.0,slip.y-28.0),dog_move);
                if dog_move<1.0 { pos.y -= (elapsed*28.0).sin().abs()*9.0; }
            }
            art::dog(c,pos,won,now,-shake*0.65);
        },
        Kind::Tea => {
            if won { pos=Point::new(ti_pos.x+47.0,ti_pos.y+7.0); }
            if dragged { c.circle(pos.x,pos.y,34.0,YELLOW); }
            art::tea(c,pos);
        },
        Kind::Slipper => art::slipper(c,pos,dragged),
    }
}

fn draw_play(c: &Canvas, game: &Game, now: f32) {
    back_button(c);
    c.rounded(Area::new(303.0,25.0,111.0,32.0),14.0,MINT);
    c.centered("ĐƠN 1 / 5",358.5,46.0,13.0,GREEN,true);
    c.label(game.level.title,18.0,111.0,34.0,INK,true);
    c.fit(game.level.question,216.0,144.0,396.0,17.0,MUTED,false);
    art::scene(c);
    let shake=game.reaction.map(|(_,t)| {
        let age=now-t;
        (age*44.0).sin()*((0.5-age).max(0.0))*13.0
    }).unwrap_or(0.0);
    for i in 0..game.level.objects.len() {
        if game.level.dragged()!=Some(i) { draw_object(c,game,i,now,shake); }
    }
    if let Some(i)=game.level.dragged() { draw_object(c,game,i,now,shake); }
    if game.level.won {
        art::speech(c,47.0,237.0,148.0,"Cổng mở rồi!");
    } else if game.level.dragged().is_none() {
        art::speech(c,218.0,346.0,171.0,"Gâu! Không cho qua!");
    }

    // Lời thoại luôn nằm riêng, không che vật thể dùng để giải đố.
    c.panel(Area::new(18.0,608.0,396.0,65.0),if game.hint { YELLOW } else { CREAM },14.0);
    if game.hint {
        c.label("GỢI Ý",31.0,628.0,12.0,GREEN,true);
        for (i,line) in game.level.hint.lines().enumerate() {
            c.fit(line,216.0,648.0+i as f32*18.0,366.0,15.0,INK,true);
        }
    } else if game.level.won {
        c.centered("Cún: Dép của tuiiii!",216.0,636.0,18.0,GREEN,true);
        c.centered("Tí: Giao hàng thành công!",216.0,657.0,15.0,INK,false);
    } else if let Some((message,_))=game.reaction {
        c.label("ỐI! THỬ LẠI NÀO",31.0,628.0,12.0,ORANGE,true);
        c.fit(message,216.0,653.0,366.0,17.0,INK,true);
    } else {
        c.label("TÍ NÓI",31.0,628.0,12.0,GREEN,true);
        c.centered("Cún ơi, cho anh giao hàng với!",216.0,653.0,17.0,INK,false);
    }
    c.button(HINT,if game.hint {"Ẩn gợi ý"} else {"Gợi ý"},YELLOW,INK);
    c.button(RETRY,"Chơi lại",CREAM,INK);
}

fn draw_won(c: &Canvas, game: &Game, now: f32) {
    draw_play(c,game,now);
    c.rect(0.0,0.0,WIDTH,HEIGHT,Color::new(0.09,0.15,0.14,0.58));
    c.panel(Area::new(30.0,154.0,372.0,454.0),CREAM,26.0);
    for (x,y,col) in [(64.0,206.0,ORANGE),(352.0,222.0,GREEN),
                      (102.0,284.0,YELLOW),(322.0,282.0,ORANGE),(76.0,252.0,MINT)] {
        c.circle(x,y,6.0,col);
        c.line(x-8.0,y-13.0,x+2.0,y-21.0,4.0,col);
    }
    c.circle(216.0,236.0,61.0,YELLOW);
    c.circle(216.0,236.0,48.0,GREEN);
    c.line(190.0,237.0,208.0,255.0,8.0,WHITE);
    c.line(208.0,255.0,242.0,216.0,8.0,WHITE);
    c.centered("Giao thành công!",216.0,337.0,31.0,GREEN,true);
    c.centered("Cún bắt được dép, Tí bắt được đơn.",216.0,376.0,17.0,INK,false);
    c.centered("Không giới hạn lượt thử!",216.0,405.0,14.0,MUTED,false);
    c.button(WIN_SELECT,"Chọn màn",GREEN,WHITE);
    c.button(WIN_RETRY,"Chơi lại màn 1",CREAM,INK);
}

#[macroquad::main(window_conf)]
async fn main() {
    // Tự xử lý touches() để chuột và touch không tạo hai lần cùng một hành động.
    macroquad::input::simulate_mouse_with_touch(false);
    let fonts=Fonts::load();
    let mut pointer=Pointer::default();
    let mut game=Game::new();
    loop {
        let now=get_time() as f32;
        let view=View::new();
        if is_key_pressed(KeyCode::Escape) {
            if game.screen==Screen::Menu {
                #[cfg(not(target_os = "android"))]
                break;
            } else { game.back(); }
        }
        if let Some(event)=pointer.poll(|p|view.world(p)) { game.handle(event,now); }
        game.update(now);

        clear_background(INK);
        let c=Canvas{ view, fonts: &fonts };
        c.rect(0.0,0.0,WIDTH,HEIGHT,PAPER);
        match game.screen {
            Screen::Menu => draw_menu(&c,now),
            Screen::Select => draw_select(&c,&game),
            Screen::Play => draw_play(&c,&game,now),
            Screen::Won => draw_won(&c,&game,now),
        }
        next_frame().await;
    }
}
