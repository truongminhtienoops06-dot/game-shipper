//! Dữ liệu câu đố độc lập với đồ họa để dễ kiểm thử và thêm màn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}
impl Point {
    pub const fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn distance(self, other: Self) -> f32 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }
    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self::new(self.x + (other.x - self.x) * t, self.y + (other.y - self.y) * t)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Area {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn contains(self, p: Point) -> bool {
        p.x >= self.x && p.x <= self.x + self.w &&
        p.y >= self.y && p.y <= self.y + self.h
    }
    pub fn clamp_center(self, p: Point, half_w: f32, half_h: f32) -> Point {
        Point::new(
            p.x.clamp(self.x + half_w, self.x + self.w - half_w),
            p.y.clamp(self.y + half_h, self.y + self.h - half_h),
        )
    }
}

pub const SCENE: Area = Area::new(18.0, 170.0, 396.0, 422.0);
pub const ROAD: Area = Area::new(35.0, 465.0, 362.0, 108.0);
pub const DOG_HOME: Point = Point::new(289.0, 438.0);
pub const TI_HOME: Point = Point::new(106.0, 438.0);
pub const SLIPPER_HOME: Point = Point::new(281.0, 505.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Gate,
    Ti,
    Dog,
    Tea,
    Slipper,
}

#[derive(Debug, Clone)]
pub struct Object {
    pub kind: Kind,
    pub home: Point,
    pub pos: Point,
    pub half_w: f32,
    pub half_h: f32,
    pub movable: bool,
}
impl Object {
    pub fn new(kind: Kind, pos: Point, half_w: f32, half_h: f32, movable: bool) -> Self {
        Self { kind, home: pos, pos, half_w, half_h, movable }
    }
    pub fn hit(&self, p: Point) -> bool {
        Area::new(self.pos.x - self.half_w, self.pos.y - self.half_h,
                  self.half_w * 2.0, self.half_h * 2.0).contains(p)
    }
}

// Thêm biến thể enum khi cần kiểu câu đố mới, không đổi struct Object.
#[derive(Debug, Clone, Copy)]
pub enum WinCondition {
    MoveAway { object: Kind, origin: Point, min_distance: f32, area: Area },
}
impl WinCondition {
    pub fn accepts(self, kind: Kind, pos: Point) -> bool {
        match self {
            Self::MoveAway { object, origin, min_distance, area } => {
                kind == object && area.contains(pos) && pos.distance(origin) >= min_distance
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    None,
    Wrong(&'static str),
    Won,
}

#[derive(Debug, Clone, Copy)]
struct Drag {
    index: usize,
    offset: Point,
}

pub struct Level {
    pub objects: Vec<Object>,
    pub condition: WinCondition,
    pub title: &'static str,
    pub question: &'static str,
    pub hint: &'static str,
    pub won: bool,
    pub mistakes: u32,
    drag: Option<Drag>,
}
impl Level {
    pub fn one() -> Self {
        Self {
            title: "Cún giữ cổng",
            question: "Giúp Tí giao trà sữa mà không bị cún đuổi!",
            hint: "Cún mê dép tổ ong.\nKéo dép xuống đường, thật xa cổng!",
            objects: vec![
                Object::new(Kind::Gate, Point::new(289.0, 319.0), 92.0, 73.0, false),
                Object::new(Kind::Ti, TI_HOME, 46.0, 65.0, false),
                Object::new(Kind::Dog, DOG_HOME, 52.0, 39.0, false),
                Object::new(Kind::Tea, Point::new(153.0, 445.0), 22.0, 30.0, true),
                Object::new(Kind::Slipper, SLIPPER_HOME, 39.0, 27.0, true),
            ],
            condition: WinCondition::MoveAway {
                object: Kind::Slipper, origin: DOG_HOME, min_distance: 140.0, area: ROAD,
            },
            won: false, mistakes: 0, drag: None,
        }
    }
    pub fn dragged(&self) -> Option<usize> { self.drag.map(|d| d.index) }
    pub fn position(&self, kind: Kind) -> Point {
        self.objects.iter().find(|o| o.kind == kind).expect("missing object").pos
    }
    pub fn press(&mut self, p: Point) -> Outcome {
        if self.won || self.drag.is_some() || !SCENE.contains(p) { return Outcome::None; }
        // Vật vẽ sau nằm trên, được chọn trước.
        if let Some(index) = self.objects.iter().rposition(|o| o.hit(p)) {
            let obj = &self.objects[index];
            if obj.movable {
                self.drag = Some(Drag {
                    index, offset: Point::new(obj.pos.x - p.x, obj.pos.y - p.y),
                });
                Outcome::None
            } else {
                let message = match obj.kind {
                    Kind::Dog => "Gâu! Xin mật khẩu... gâu gâu!",
                    Kind::Gate => "Cổng: Muốn mở thì hỏi bảo vệ bốn chân!",
                    Kind::Ti => "Tí: Em ship trà sữa, không ship thịt!",
                    _ => "Tí: Hình như không phải cái này.",
                };
                self.wrong(message)
            }
        } else {
            self.wrong("Tí: Đất ở đây không có nút bí mật nha!")
        }
    }
    pub fn move_to(&mut self, p: Point) {
        if let Some(d) = self.drag {
            let obj = &mut self.objects[d.index];
            let target = Point::new(p.x + d.offset.x, p.y + d.offset.y);
            obj.pos = SCENE.clamp_center(target, obj.half_w, obj.half_h);
        }
    }
    pub fn release(&mut self, p: Point) -> Outcome {
        self.move_to(p);
        let Some(d) = self.drag.take() else { return Outcome::None; };
        let obj = &mut self.objects[d.index];
        if SCENE.contains(p) && self.condition.accepts(obj.kind, obj.pos) {
            self.won = true;
            return Outcome::Won;
        }
        let message = match obj.kind {
            Kind::Slipper => "Gâu! Dép gần quá, tui vẫn giữ cổng!",
            Kind::Tea => "Cún: Không uống trà sữa, chỉ gặm dép!",
            _ => "Tí: Kế hoạch này hơi sai sai...",
        };
        obj.pos = obj.home;
        self.wrong(message)
    }
    pub fn cancel(&mut self) {
        if let Some(d) = self.drag.take() {
            self.objects[d.index].pos = self.objects[d.index].home;
        }
    }
    fn wrong(&mut self, message: &'static str) -> Outcome {
        self.mistakes = self.mistakes.saturating_add(1);
        Outcome::Wrong(message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn move_slipper_far_away_wins() {
        let mut level = Level::one();
        assert_eq!(level.press(SLIPPER_HOME), Outcome::None);
        level.move_to(Point::new(91.0, 532.0));
        assert_eq!(level.release(Point::new(91.0, 532.0)), Outcome::Won);
        assert!(level.won);
        assert_eq!(level.position(Kind::Slipper), Point::new(91.0, 532.0));
    }
    #[test]
    fn short_drag_is_wrong_and_resets() {
        let mut level = Level::one();
        level.press(SLIPPER_HOME);
        assert!(matches!(level.release(Point::new(252.0, 513.0)), Outcome::Wrong(_)));
        assert_eq!(level.position(Kind::Slipper), SLIPPER_HOME);
        assert!(!level.won);
        assert_eq!(level.mistakes, 1);
    }
    #[test]
    fn wrong_item_cannot_win() {
        let mut level = Level::one();
        level.press(level.position(Kind::Tea));
        assert!(matches!(level.release(Point::new(91.0, 532.0)), Outcome::Wrong(_)));
        assert!(!level.won);
    }
    #[test]
    fn cancel_and_outside_drop_are_safe() {
        let mut level = Level::one();
        level.press(SLIPPER_HOME);
        level.move_to(Point::new(80.0, 530.0));
        level.cancel();
        assert_eq!(level.position(Kind::Slipper), SLIPPER_HOME);
        assert_eq!(level.mistakes, 0);
        level.press(SLIPPER_HOME);
        assert!(matches!(level.release(Point::new(-20.0, 530.0)), Outcome::Wrong(_)));
        assert!(!level.won);
    }
    #[test]
    fn unlimited_retries_then_success() {
        let mut level = Level::one();
        for _ in 0..100 {
            level.press(DOG_HOME);
        }
        assert_eq!(level.mistakes, 100);
        level.press(SLIPPER_HOME);
        assert_eq!(level.release(Point::new(91.0, 532.0)), Outcome::Won);
    }
    #[test]
    fn cannot_win_by_dragging_to_sky() {
        let mut level = Level::one();
        level.press(SLIPPER_HOME);
        assert!(matches!(level.release(Point::new(80.0, 240.0)), Outcome::Wrong(_)));
        assert!(!level.won);
    }
}
