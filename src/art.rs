//! Hình vẽ 2D nguyên bản: toàn bộ bằng hình học, không cần tải ảnh.
use macroquad::prelude::{Color, WHITE};
use crate::model::{Area, Point};
use crate::ui::*;

const BROWN: Color = Color::new(0.59, 0.33, 0.18, 1.0);
const FUR: Color = Color::new(0.89, 0.64, 0.36, 1.0);
const SKIN: Color = Color::new(1.0, 0.75, 0.54, 1.0);
const BLUE: Color = Color::new(0.30, 0.46, 0.62, 1.0);
const ROAD_COL: Color = Color::new(0.88, 0.82, 0.70, 1.0);
const WALL: Color = Color::new(0.99, 0.89, 0.65, 1.0);

fn cloud(c: &Canvas, x: f32, y: f32) {
    c.rounded(Area::new(x-26.0,y-7.0,70.0,18.0),9.0,WHITE);
    c.circle(x-5.0,y-10.0,16.0,WHITE);
    c.circle(x+18.0,y-12.0,19.0,WHITE);
}
fn shrub(c: &Canvas, x: f32, y: f32) {
    for (dx,dy,r) in [(-18.0,0.0,17.0),(0.0,-9.0,24.0),(19.0,0.0,17.0)] {
        c.circle(x+dx,y+dy,r,GREEN);
        c.circle(x+dx-2.0,y+dy-3.0,r-4.0,MINT);
    }
}

pub fn scene(c: &Canvas) {
    c.panel(Area::new(18.0,170.0,396.0,422.0),SKY,22.0);
    cloud(c,64.0,218.0); cloud(c,350.0,205.0);
    c.circle(156.0,214.0,24.0,YELLOW);
    // Nhà phía sau cổng.
    c.rect(200.0,252.0,190.0,153.0,CREAM);
    c.triangle((180.0,253.0),(295.0,189.0),(401.0,253.0),INK);
    c.triangle((189.0,250.0),(295.0,198.0),(392.0,250.0),ORANGE);
    c.rounded(Area::new(219.0,271.0,53.0,46.0),7.0,INK);
    c.rounded(Area::new(223.0,275.0,45.0,38.0),5.0,SKY);
    c.line(245.5,275.0,245.5,313.0,3.0,INK);
    c.line(223.0,294.0,268.0,294.0,3.0,INK);
    c.rounded(Area::new(312.0,270.0,59.0,34.0),5.0,INK);
    c.fit("NHÀ 08",341.5,292.0,53.0,12.5,WHITE,true);
    // Đường làng và sân.
    c.rect(20.0,391.0,392.0,146.0,MINT);
    c.rect(20.0,465.0,392.0,112.0,ROAD_COL);
    c.rounded(Area::new(20.0,557.0,392.0,33.0),18.0,ROAD_COL);
    c.triangle((239.0,389.0),(345.0,389.0),(395.0,465.0),WALL);
    c.triangle((239.0,389.0),(395.0,465.0),(205.0,465.0),WALL);
    c.line(20.0,465.0,412.0,465.0,3.0,INK);
    c.line(20.0,566.0,412.0,566.0,2.0,MUTED);
    for x in [58.0,175.0,292.0,383.0] {
        c.line(x,552.0,x+18.0,552.0,3.0,CREAM);
    }
    // Tường thấp, cây và bảng bên trái.
    c.rect(22.0,304.0,178.0,93.0,INK);
    c.rect(25.0,309.0,172.0,87.0,WALL);
    for y in [335.0,365.0] { c.line(25.0,y,197.0,y,2.0,ORANGE); }
    for (x,y) in [(54.0,309.0),(125.0,309.0),(87.0,335.0),(158.0,335.0),(54.0,365.0),(125.0,365.0)] {
        c.line(x,y,x,y+25.0,2.0,ORANGE);
    }
    shrub(c,48.0,393.0); shrub(c,165.0,393.0);
    c.rect(74.0,329.0,7.0,62.0,INK);
    c.panel(Area::new(36.0,303.0,87.0,43.0),YELLOW,7.0);
    c.centered("CẨN THẬN",79.5,320.0,10.0,INK,true);
    c.centered("CÚN DỮ!",79.5,336.0,13.0,INK,true);
}

pub fn gate(c: &Canvas, p: Point, opened: bool) {
    let x = p.x; let y=p.y;
    // Trụ cổng, thanh ngang, then cửa.
    for dx in [-88.0,88.0] {
        c.rounded(Area::new(x+dx-10.0,y-8.0,20.0,81.0),4.0,INK);
        c.rect(x+dx-6.0,y-3.0,12.0,74.0,WALL);
        c.rounded(Area::new(x+dx-15.0,y-13.0,30.0,13.0),3.0,INK);
    }
    for side in [-1.0,1.0] {
        let start=x+side*78.0;
        let end=if opened { x+side*53.0 } else { x };
        c.line(start,y+2.0,end,y+12.0,7.0,GREEN);
        c.line(start,y+64.0,end,y+64.0,7.0,GREEN);
        for i in 0..=5 {
            let t=i as f32/5.0;
            let px=start+(end-start)*t;
            c.line(px,y+2.0+10.0*t,px,y+66.0,6.0,INK);
            c.line(px,y+4.0+10.0*t,px,y+64.0,3.0,MINT);
        }
    }
    if !opened { c.rounded(Area::new(x-9.0,y+35.0,18.0,11.0),4.0,YELLOW); }
}

pub fn ti(c: &Canvas, p: Point, happy: bool, shake: f32, scale: f32) {
    let x=p.x+shake; let y=p.y;
    let xx=|a:f32|x+a*scale;
    let yy=|a:f32|y+a*scale;
    let r=|a:f32|a*scale;
    // Túi giữ nhiệt.
    c.rounded(Area::new(xx(-42.0),yy(-6.0),r(46.0),r(57.0)),r(10.0),INK);
    c.rounded(Area::new(xx(-38.0),yy(-2.0),r(38.0),r(49.0)),r(8.0),YELLOW);
    c.line(xx(-34.0),yy(18.0),xx(-5.0),yy(18.0),r(3.0),INK);
    // Chân, giày.
    for dx in [-12.0,15.0] {
        c.rounded(Area::new(xx(dx-7.0),yy(29.0),r(15.0),r(31.0)),r(6.0),INK);
        c.rounded(Area::new(xx(dx-5.0),yy(31.0),r(11.0),r(25.0)),r(4.0),BLUE);
        c.rounded(Area::new(xx(dx-10.0),yy(52.0),r(24.0),r(11.0)),r(5.0),INK);
    }
    c.rounded(Area::new(xx(-27.0),yy(-9.0),r(55.0),r(49.0)),r(16.0),INK);
    c.rounded(Area::new(xx(-24.0),yy(-6.0),r(49.0),r(43.0)),r(13.0),ORANGE);
    c.line(xx(-15.0),yy(-2.0),xx(-3.0),yy(35.0),r(6.0),YELLOW);
    c.line(xx(21.0),yy(7.0),xx(38.0),yy(12.0),r(14.0),INK);
    c.line(xx(21.0),yy(7.0),xx(38.0),yy(12.0),r(9.0),SKIN);
    // Đầu và mũ bảo hiểm.
    c.circle(xx(0.0),yy(-34.0),r(34.0),INK);
    c.circle(xx(0.0),yy(-34.0),r(30.0),SKIN);
    c.circle(xx(-27.0),yy(-31.0),r(8.0),INK);
    c.circle(xx(-27.0),yy(-31.0),r(5.0),SKIN);
    c.rounded(Area::new(xx(-33.0),yy(-68.0),r(66.0),r(29.0)),r(15.0),INK);
    c.rounded(Area::new(xx(-29.0),yy(-65.0),r(58.0),r(23.0)),r(12.0),ORANGE);
    c.rounded(Area::new(xx(-17.0),yy(-44.0),r(53.0),r(7.0)),r(3.0),INK);
    c.circle(xx(-10.0),yy(-28.0),r(3.0),INK);
    c.circle(xx(13.0),yy(-28.0),r(3.0),INK);
    if happy {
        c.circle(xx(3.0),yy(-15.0),r(8.0),INK);
        c.circle(xx(4.0),yy(-12.0),r(4.0),ORANGE);
    } else {
        c.line(xx(-3.0),yy(-14.0),xx(10.0),yy(-15.0),r(2.0),INK);
        c.line(xx(10.0),yy(-15.0),xx(14.0),yy(-11.0),r(2.0),INK);
    }
}

pub fn tea(c: &Canvas, p: Point) {
    let x=p.x; let y=p.y;
    c.line(x+5.0,y-12.0,x+11.0,y-34.0,6.0,INK);
    c.line(x+5.0,y-12.0,x+11.0,y-34.0,3.0,ORANGE);
    c.triangle((x-19.0,y-20.0),(x+19.0,y-20.0),(x+13.0,y+26.0),INK);
    c.triangle((x-19.0,y-20.0),(x+13.0,y+26.0),(x-13.0,y+26.0),INK);
    c.rounded(Area::new(x-13.0,y-15.0,26.0,36.0),5.0,WALL);
    c.rounded(Area::new(x-21.0,y-21.0,42.0,9.0),4.0,INK);
    c.rounded(Area::new(x-18.0,y-19.0,36.0,5.0),2.0,CREAM);
    c.rounded(Area::new(x-11.0,y-6.0,22.0,12.0),3.0,YELLOW);
    for dx in [-7.0,0.0,7.0] { c.circle(x+dx,y+15.0,3.0,BROWN); }
}

pub fn dog(c: &Canvas, p: Point, happy: bool, time: f32, shake: f32) {
    let x=p.x+shake; let y=p.y;
    let wag=(time*8.0).sin()*if happy {13.0} else {6.0};
    c.line(x+38.0,y+4.0,x+55.0,y-20.0+wag,12.0,INK);
    c.line(x+38.0,y+4.0,x+55.0,y-20.0+wag,7.0,FUR);
    for dx in [-18.0,25.0] {
        c.rounded(Area::new(x+dx-8.0,y+12.0,20.0,25.0),7.0,INK);
        c.rounded(Area::new(x+dx-5.0,y+15.0,14.0,18.0),5.0,FUR);
    }
    c.rounded(Area::new(x-25.0,y-12.0,75.0,44.0),21.0,INK);
    c.rounded(Area::new(x-22.0,y-9.0,69.0,38.0),18.0,FUR);
    // Tai cụp, mặt tròn.
    c.circle(x-42.0,y-17.0,15.0,INK); c.circle(x-42.0,y-17.0,11.0,BROWN);
    c.circle(x+3.0,y-21.0,14.0,INK); c.circle(x+3.0,y-21.0,10.0,BROWN);
    c.circle(x-18.0,y-10.0,32.0,INK);
    c.circle(x-18.0,y-10.0,28.0,FUR);
    c.rounded(Area::new(x-40.0,y-7.0,44.0,24.0),12.0,CREAM);
    c.circle(x-29.0,y-16.0,3.5,INK); c.circle(x-7.0,y-16.0,3.5,INK);
    c.circle(x-18.0,y-1.0,6.5,INK);
    if happy {
        c.rounded(Area::new(x-24.0,y+6.0,12.0,17.0),6.0,ORANGE);
    } else {
        c.line(x-35.0,y-25.0,x-23.0,y-20.0,2.7,INK);
        c.line(x-11.0,y-20.0,x+1.0,y-25.0,2.7,INK);
        c.line(x-24.0,y+9.0,x-12.0,y+9.0,2.3,INK);
    }
    c.rounded(Area::new(x-7.0,y+17.0,24.0,8.0),4.0,ORANGE);
    c.circle(x+4.0,y+27.0,5.5,YELLOW);
}

pub fn slipper(c: &Canvas, p: Point, dragging: bool) {
    let x=p.x; let y=p.y;
    if dragging { c.circle(x,y,39.0,YELLOW); }
    c.rounded(Area::new(x-36.0,y-20.0,72.0,41.0),18.0,INK);
    c.rounded(Area::new(x-32.0,y-17.0,64.0,34.0),15.0,GREEN);
    c.rounded(Area::new(x-32.0,y-18.0,38.0,33.0),13.0,MINT);
    for row in 0..3 {
        for col in 0..3 {
            c.circle(x-23.0 + col as f32*10.0,y-9.0+row as f32*9.0,2.6,GREEN);
        }
    }
    c.line(x+10.0,y+11.0,x+25.0,y+11.0,2.0,MINT);
}

pub fn speech(c: &Canvas, x: f32, y: f32, w: f32, text: &str) {
    c.triangle((x+w*0.55,y+33.0),(x+w*0.68,y+33.0),(x+w*0.55,y+47.0),INK);
    c.panel(Area::new(x,y,w,35.0),CREAM,13.0);
    c.fit(text,x+w/2.0,y+23.0,w-14.0,16.0,INK,true);
}
