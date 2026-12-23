//! Векторні піктограми й ілюстрація, які масштабуються разом з інтерфейсом.
use egui::*;
use std::f32::consts::TAU;
pub fn rgb(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0., 1.)).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}
pub fn flower(p: &Painter, center: Pos2, r: f32, color: Color32, phase: f32) {
    let mut m = Mesh::default();
    m.colored_vertex(center, color);
    for i in 0..=240 {
        let a = TAU * i as f32 / 240.;
        let dir = Vec2::angled(a);
        let edge = center + dir * r * (0.955 + 0.045 * (12. * a + phase).cos());
        m.colored_vertex(edge, color);
        m.colored_vertex(edge + dir, Color32::TRANSPARENT);
        if i > 0 {
            let n = i * 2 + 1;
            m.add_triangle(0, n - 2, n);
            m.add_triangle(n - 2, n - 1, n);
            m.add_triangle(n, n - 1, n + 1);
        }
    }
    p.add(m);
}
pub fn brand_logo(p: &Painter, c: Pos2, r: f32, fill: Color32, fg: Color32, dot: Color32) {
    let mut m = Mesh::default();
    m.colored_vertex(c, fill);
    for i in 0..=160 {
        let a = TAU * i as f32 / 160.;
        let dir = Vec2::angled(a);
        let edge = c + dir * r * (0.935 + 0.065 * (8. * a).cos());
        m.colored_vertex(edge, fill);
        m.colored_vertex(edge + dir, Color32::TRANSPARENT);
        if i > 0 {
            let n = i * 2 + 1;
            m.add_triangle(0, n - 2, n);
            m.add_triangle(n - 2, n - 1, n);
            m.add_triangle(n, n - 1, n + 1);
        }
    }
    p.add(m);
    // Open geometric "C" diagnostic arc (42°..318°)
    let a1 = 42_f32.to_radians();
    let a2 = 318_f32.to_radians();
    let arc_pts: Vec<Pos2> = (0..=40)
        .map(|i| {
            let a = a1 + (a2 - a1) * (i as f32 / 40.);
            c + Vec2::angled(a) * (r * 0.58)
        })
        .collect();
    p.add(Shape::line(arc_pts, Stroke::new(r * 0.12, fg)));
    // Pulse-to-checkmark stroke sweeping upward
    let check_pts = [
        (-0.353, 0.04),
        (-0.167, 0.04),
        (-0.06, 0.233),
        (0.287, -0.233),
    ]
    .map(|(x, y)| c + vec2(x * r, y * r));
    p.add(Shape::line(check_pts.to_vec(), Stroke::new(r * 0.13, fg)));
    // Mint verified status dot at checkmark tip
    p.circle_filled(c + vec2(0.383 * r, -0.273 * r), r * 0.12, dot);
}
pub fn icon(p: &Painter, c: Pos2, id: usize, col: Color32) {
    let at = |x, y| c + vec2(x, y);
    let s = Stroke::new(1.8_f32, col);
    let ln = |a, b| {
        p.line_segment([a, b], s);
    };
    let path = |v| {
        p.add(Shape::line(v, s));
    };
    let rect = |x, y, w, h| {
        p.rect_stroke(
            Rect::from_center_size(at(x, y), vec2(w, h)),
            3,
            s,
            StrokeKind::Middle,
        );
    };
    match id {
        0 => {
            rect(-1., 0., 17., 11.);
            ln(at(10., -2.), at(10., 2.));
            for x in [-6., -2., 2.] {
                ln(at(x, -2.7), at(x, 2.7));
            }
        }
        1 => {
            rect(0., 0., 18., 17.);
            ln(at(-9., 1.), at(9., 1.));
            ln(at(-5., 4.8), at(0., 4.8));
            p.circle_filled(at(5., 4.8), 1., col);
        }
        2 => {
            rect(0., 0., 14., 14.);
            rect(0., 0., 6., 6.);
            for v in [-4., 0., 4.] {
                for k in [-1., 1.] {
                    ln(at(k * 7., v), at(k * 10., v));
                    ln(at(v, k * 7.), at(v, k * 10.));
                }
            }
        }
        3 => {
            path(vec![
                at(0., 10.),
                at(-5., 6.),
                at(-8., 0.),
                at(-8., -6.),
                at(0., -10.),
                at(8., -6.),
                at(8., 0.),
                at(5., 6.),
                at(0., 10.),
            ]);
            path(vec![at(-4., -1.), at(-1., 2.), at(4., -3.)]);
        }
        4 => {
            rect(-2., -2., 16., 13.);
            ln(at(-2., 4.), at(-2., 8.));
            ln(at(-7., 8.), at(2., 8.));
            p.rect_filled(Rect::from_center_size(at(7., 3.), vec2(8., 13.)), 2, col);
            ln(at(6., 7.), at(8., 7.));
        }
        5 => {
            for x in [-5., 5.] {
                for y in [-5., 5.] {
                    p.rect_filled(Rect::from_center_size(at(x, y), Vec2::splat(8.)), 1, col);
                }
            }
        }
        6 => {
            ln(at(0., -9.), at(0., 4.));
            path(vec![at(-5., -1.), at(0., 4.), at(5., -1.)]);
            path(vec![at(-8., 3.), at(-8., 8.), at(8., 8.), at(8., 3.)]);
        }
        7 => {
            path(
                (0..31)
                    .map(|i| c + Vec2::angled(0.3 + i as f32 * 0.173) * 8.)
                    .collect(),
            );
            path(vec![at(1., -5.), at(7., -5.), at(7., -11.)]);
        }
        8 => {
            p.circle_stroke(c, 4.5, s);
            for i in 0..8 {
                let v = Vec2::angled(TAU * i as f32 / 8.);
                ln(c + v * 7., c + v * 10.);
            }
        }
        9 => {
            path(
                (0..=22)
                    .map(|i| c + Vec2::angled(0.15 + i as f32 * 0.2) * 9.)
                    .chain(
                        (0..=16).map(|i| at(6., -6.) + Vec2::angled(3.52 - i as f32 * 0.15) * 8.),
                    )
                    .collect(),
            );
        }
        13 => {
            rect(0., 0., 22., 15.);
            for x in [-7., -3.5, 0., 3.5, 7.] {
                for y in [-3.5, 0.] {
                    p.circle_filled(at(x, y), 0.9, col);
                }
            }
            ln(at(-5., 4.), at(5., 4.));
        }
        10 => path(vec![at(-6., 0.), at(-2., 4.), at(6., -5.)]),
        11 => path(vec![
            at(-11., 0.),
            at(-6., 0.),
            at(-3., -8.),
            at(1., 8.),
            at(5., -2.),
            at(7., 0.),
            at(11., 0.),
        ]),
        _ => {
            ln(at(-5., -5.), at(5., 5.));
            ln(at(-5., 5.), at(5., -5.));
        }
    }
}
pub fn wave(p: &Painter, r: Rect, progress: f32, fg: Color32, bg: Color32, time: f32) {
    let y = r.center().y;
    let w = r.width() * progress.clamp(0., 1.);
    if w + 9. < r.width() {
        p.line_segment([pos2(r.left() + w + 9., y), pos2(r.right(), y)], (4., bg));
    }
    p.circle_filled(pos2(r.right(), y), 3., fg);
    let pts = (0..=w as usize)
        .map(|i| {
            let x = i as f32;
            pos2(r.left() + x, y + 3.5 * (TAU * x / 31. - time * 6.).sin())
        })
        .collect();
    p.add(Shape::line(pts, Stroke::new(3.5_f32, fg)));
}
pub fn tablet(p: &Painter, center: Pos2, accent: Color32) {
    let pt = |x, y| center + vec2(x, y);
    let quad = |points: [Pos2; 4], col| {
        p.add(Shape::convex_polygon(points.to_vec(), col, Stroke::NONE));
    };
    for (x, y, r) in [
        (-99., -41., 6.),
        (96., 15., 9.),
        (76., -53., 4.),
        (-116., -24., 3.),
    ] {
        for a in [0., TAU / 4.] {
            let v = Vec2::angled(a) * r;
            p.line_segment([pt(x, y) - v, pt(x, y) + v], (2., accent));
        }
    }
    p.add(Shape::ellipse_filled(
        pt(-8., 56.),
        vec2(100., 6.),
        Color32::from_black_alpha(22),
    ));
    let screen = |u: f32, v: f32| pt(-51. + 131. * u - 21. * v, -50. - 10. * u + 91. * v);
    let key = |u: f32, v: f32| screen(u, 1.) + vec2(-37. * v, 20. * v);
    let panel = |f: &dyn Fn(f32, f32) -> Pos2, x, y, w: f32, h: f32, col| {
        quad([f(x, y), f(x + w, y), f(x + w, y + h), f(x, y + h)], col)
    };
    quad(
        [
            screen(1., 0.18),
            pt(83., 32.),
            pt(61., 34.),
            screen(0.95, 0.7),
        ],
        rgb(0x77758d),
    );
    panel(&screen, -0.012, -0.015, 1.034, 1.04, rgb(0x87889b));
    panel(&screen, 0., 0., 1., 1., rgb(0x262535));
    panel(&screen, 0.04, 0.07, 0.92, 0.86, rgb(0xc2b8ff));
    // Плавні смуги на дисплеї в координатах площини планшета.
    for j in 0..4 {
        let col = [0x9184ff, 0x7053e7, 0x5230bd, 0x362678][j];
        let top = |x: f32| 0.25 + 0.12 * j as f32 + 0.14 * (x * 6. + j as f32 * 0.52).sin();
        for i in 0..52 {
            let a = 0.04 + 0.92 * i as f32 / 52.;
            let b = a + 0.019;
            quad(
                [
                    screen(a, top(a)),
                    screen(b, top(b)),
                    screen(b, 0.93),
                    screen(a, 0.93),
                ],
                rgb(col),
            );
        }
    }
    p.circle_filled(screen(0.5, 0.035), 1.2, rgb(0x9788d6));
    panel(&key, 0., 0., 1., 1.08, rgb(0x282638));
    panel(&key, 0., 0., 1., 1., rgb(0x777486));
    for i in 0..12 {
        for j in 0..4 {
            panel(
                &key,
                0.04 + i as f32 * 0.077,
                0.07 + j as f32 * 0.155,
                0.064,
                0.112,
                rgb(0x373645),
            );
        }
    }
    panel(&key, 0.36, 0.71, 0.28, 0.22, rgb(0x534f64));
}
