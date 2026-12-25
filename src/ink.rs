use crate::{brain::*, short, R};
use ab_glyph::{point, Font, FontArc, ScaleFont};
use tiny_skia::*;
fn paint(c: [u8; 4]) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(c[0], c[1], c[2], c[3]);
    p
}
fn outline(map: &mut Pixmap, path: &Path, k: f32) {
    for (w, color) in [
        (7., [18, 38, 77, 160]),
        (4.5, [249, 253, 255, 255]),
        (2.5, [24, 128, 255, 255]),
    ] {
        map.stroke_path(
            path,
            &paint(color),
            &Stroke {
                width: w * k,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Default::default()
            },
            Transform::identity(),
            None,
        );
    }
}
fn label(map: &mut Pixmap, font: &FontArc, x: f32, y: f32, k: f32, text: &str) {
    let font = font.as_scaled(15. * k);
    let mut glyphs = vec![];
    let mut width = 0.;
    for c in short(text, 44).chars() {
        let g = font.glyph_id(c);
        width += font.h_advance(g);
        glyphs.push(g)
    }
    let (w, h) = (width + 26. * k, 32. * k);
    let lx = (x - w * 0.5).clamp(3., (map.width() as f32 - w - 3.).max(3.));
    let ly = if y > 100. * k {
        y - 85. * k
    } else {
        y + 45. * k
    };
    let ly = ly.clamp(1., (map.height() as f32 - h - 2.).max(1.));
    let mut p = PathBuilder::new();
    let r = h / 2.;
    p.move_to(lx + r, ly);
    p.line_to(lx + w - r, ly);
    p.cubic_to(
        lx + w + 5. * k,
        ly,
        lx + w + 5. * k,
        ly + h,
        lx + w - r,
        ly + h,
    );
    p.line_to(lx + r, ly + h);
    p.cubic_to(lx - 5. * k, ly + h, lx - 5. * k, ly, lx + r, ly);
    p.close();
    let path = p.finish().unwrap();
    map.fill_path(
        &path,
        &paint([19, 39, 73, 246]),
        FillRule::Winding,
        Transform::identity(),
        None,
    );
    map.stroke_path(
        &path,
        &paint([150, 207, 255, 255]),
        &Stroke {
            width: 1.2 * k,
            ..Default::default()
        },
        Transform::identity(),
        None,
    );
    let mut left = lx + 13. * k;
    for id in glyphs {
        let mut g = id.with_scale(font.scale());
        g.position = point(left, ly + 0.5 * (h + font.ascent() + font.descent()));
        if let Some(out) = font.outline_glyph(g) {
            let pos = out.px_bounds().min;
            let mw = map.width() as i32;
            let mh = map.height() as i32;
            out.draw(|i, j, f| {
                let a = pos.x as i32 + i as i32;
                let b = pos.y as i32 + j as i32;
                if a >= 0 && b >= 0 && a < mw && b < mh {
                    let off = ((b * mw + a) * 4) as usize;
                    for v in &mut map.data_mut()[off..off + 4] {
                        *v = (*v as f32 * (1. - f) + 255. * f) as u8;
                    }
                }
            });
        }
        left += font.h_advance(id);
    }
}
pub fn draw(d: Screen, marks: &[Step], k: f32) -> R<Pixmap> {
    let mut map = Pixmap::new(d.w as u32, d.h as u32).ok_or("Zbyt duży monitor.")?;
    let font = std::env::var_os("SystemRoot")
        .map(std::path::PathBuf::from)
        .and_then(|p| std::fs::read(p.join("Fonts/seguisb.ttf")).ok())
        .and_then(|v| FontArc::try_from_vec(v).ok());
    for s in marks {
        let (x, y) = s.start();
        let (x, y) = d.pixel(x, y);
        let (x, y) = (x as f32, y as f32);
        let (a, b) = s.end();
        let (a, b) = d.pixel(a, b);
        let (a, b) = (a as f32, b as f32);
        let mut p = PathBuilder::new();
        use Kind::*;
        match s.action {
            Arrow | Drag => {
                let angle = (b - y).atan2(a - x);
                p.move_to(x, y);
                p.line_to(a, b);
                for da in [-0.5, 0.5] {
                    p.move_to(a, b);
                    p.line_to(
                        a - 18. * k * (angle + da).cos(),
                        b - 18. * k * (angle + da).sin(),
                    );
                }
            }
            Box => {
                if let Some(r) = Rect::from_ltrb(x.min(a), y.min(b), x.max(a), y.max(b)) {
                    p.push_rect(r)
                }
            }
            Circle => p.push_circle(x, y, 38. * k),
            Note => p.push_circle(x, y, 5. * k),
            _ => {
                p.push_circle(x, y, 14. * k);
                p.move_to(x + 12. * k, y + 12. * k);
                p.line_to(x + 31. * k, y + 31. * k);
                p.move_to(x + 13. * k, y + 22. * k);
                p.line_to(x + 12. * k, y + 12. * k);
                p.line_to(x + 22. * k, y + 13. * k);
            }
        }
        if let Some(path) = p.finish() {
            outline(&mut map, &path, k)
        }
        if let Some(f) = &font {
            let t = if s.input() || s.text.is_empty() {
                &s.why
            } else {
                &s.text
            };
            if !t.is_empty() {
                label(&mut map, f, x, y, k, t)
            }
        }
    }
    Ok(map)
}
#[test]
fn transparent_layer() {
    let s: Step = serde_json::from_str(r#"{"action":"point","x":500,"y":500}"#).unwrap();
    let m = draw(Screen { w: 240, h: 200 }, &[s], 1.).unwrap();
    assert!(m.pixels().iter().any(|v| v.alpha() == 255));
    assert_eq!(m.pixel(1, 1).unwrap().alpha(), 0);
}
