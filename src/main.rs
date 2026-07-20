use raylib::prelude::*;

#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

//---------------------------
// Bresenham simple
//---------------------------
fn bresenham(d: &mut RaylibDrawHandle, p0: Point, p1: Point, color: Color) {
    let mut x0 = p0.x;
    let mut y0 = p0.y;

    let x1 = p1.x;
    let y1 = p1.y;

    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();

    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };

    let mut err = dx - dy;

    loop {
        d.draw_pixel(x0, y0, color);

        if x0 == x1 && y0 == y1 {
            break;
        }

        let e2 = err * 2;

        if e2 > -dy {
            err -= dy;
            x0 += sx;
        }

        if e2 < dx {
            err += dx;
            y0 += sy;
        }
    }
}

//---------------------------
// Dibuja el contorno
//---------------------------
fn draw_polygon(
    d: &mut RaylibDrawHandle,
    poly: &[Point],
    color: Color,
) {
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];

        bresenham(d, a, b, color);
    }
}

//---------------------------
// ScanLine
//---------------------------
fn fill_polygon(
    d: &mut RaylibDrawHandle,
    poly: &[Point],
    color: Color,
) {
    let mut ymin = poly[0].y;
    let mut ymax = poly[0].y;

    for p in poly {
        ymin = ymin.min(p.y);
        ymax = ymax.max(p.y);
    }

    for y in ymin..=ymax {

        let mut intersections: Vec<i32> = Vec::new();

        for i in 0..poly.len() {

            let p1 = poly[i];
            let p2 = poly[(i + 1) % poly.len()];

            if p1.y == p2.y {
                continue;
            }

            let (a, b) = if p1.y < p2.y {
                (p1, p2)
            } else {
                (p2, p1)
            };

            if y >= a.y && y < b.y {

                let x = a.x as f32
                    + (y - a.y) as f32
                    * (b.x - a.x) as f32
                    / (b.y - a.y) as f32;

                intersections.push(x as i32);
            }
        }

        intersections.sort();

        let mut i = 0;

        while i + 1 < intersections.len() {

            let x1 = intersections[i];
            let x2 = intersections[i + 1];

            bresenham(
                d,
                Point { x: x1, y },
                Point { x: x2, y },
                color,
            );

            i += 2;
        }
    }
}

//---------------------------
// Dibuja y rellena
//---------------------------
fn polygon(
    d: &mut RaylibDrawHandle,
    poly: &[Point],
    fill: Color,
    border: Color,
) {
    fill_polygon(d, poly, fill);
    draw_polygon(d, poly, border);
}

fn main() {

    let (mut rl, thread) = raylib::init()
        .size(900, 500)
        .title("Bresenham + ScanLine")
        .build();

    rl.set_target_fps(60);

    // AQUÍ VAN TUS POLÍGONOS

    let pol1 = [
    Point{x:165,y:380},
    Point{x:185,y:360},
    Point{x:180,y:330},
    Point{x:207,y:345},
    Point{x:233,y:330},
    Point{x:230,y:360},
    Point{x:250,y:380},
    Point{x:220,y:385},
    Point{x:205,y:410},
    Point{x:193,y:383},
];

let pol2 = [
    Point{x:321,y:335},
    Point{x:288,y:286},
    Point{x:339,y:251},
    Point{x:374,y:302},
];

let pol3 = [
    Point{x:377,y:249},
    Point{x:411,y:197},
    Point{x:436,y:249},
];

let pol4 = [
    Point{x:413,y:177},
    Point{x:448,y:159},
    Point{x:502,y:88},
    Point{x:553,y:53},
    Point{x:535,y:36},
    Point{x:676,y:37},
    Point{x:660,y:52},
    Point{x:750,y:145},
    Point{x:761,y:179},
    Point{x:672,y:192},
    Point{x:659,y:214},
    Point{x:615,y:214},
    Point{x:632,y:230},
    Point{x:580,y:230},
    Point{x:597,y:215},
    Point{x:552,y:214},
    Point{x:517,y:144},
    Point{x:466,y:180},
];
let hole = [
    Point { x: 682, y: 175 },
    Point { x: 708, y: 120 },
    Point { x: 735, y: 148 },
    Point { x: 739, y: 170 },
];


    while !rl.window_should_close() {

        let mut d = rl.begin_drawing(&thread);

        d.clear_background(Color::WHITE);

        // AQUÍ SE DIBUJAN

        polygon(
    &mut d,
    &pol1,
    Color::PINK,
    Color::BLACK,
);

polygon(
    &mut d,
    &pol2,
    Color::GREEN,
    Color::BLACK,
);

polygon(
    &mut d,
    &pol3,
    Color::BLUE,
    Color::BLACK,
);

// Polígono exterior
polygon(
    &mut d,
    &pol4,
    Color::YELLOW,
    Color::BLACK,
);

// Agujero: se pinta del color del fondo
polygon(
    &mut d,
    &hole,
    Color::WHITE,
    Color::BLACK,
);

    }
}