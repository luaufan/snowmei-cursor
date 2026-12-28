//! Cairo renderer for sessions without a working EGL/GLES3 context.
use crate::paint::{Cairo, Canvas, Scene, Surface};
use snowmei_core::rig::{self, hex_rgb, lerp, EarStyle};
use std::{
    f64::consts::{PI, TAU},
    io,
};

const OVER: i32 = 2;
const IN: i32 = 3;
const ATOP: i32 = 5;
type Point = [f64; 4];
type Tail = [(Point, f64, f64); 13];

pub fn draw(api: &Cairo, cr: &Canvas<'_>, scene: &Scene<'_>, disc: bool) -> io::Result<()> {
    let p = scene.frame.pose;
    let coat = scene.frame.coat;
    let fur = hex_rgb(coat.fur);
    let shade = hex_rgb(coat.fur_shade);
    let light = hex_rgb(coat.fur_highlight);
    let [cx, cy] = scene.at;
    let s = scene.scale;
    let shadow = p.shadow_alpha * if disc { 0.94 } else { 0.22 };
    cr.save();
    cr.translate(cx, cy + 4.0 * s);
    if disc {
        cr.scale(52.0 * s * p.shadow_scale, 20.0 * s * p.shadow_scale);
        cr.color([0.79, 0.80, 0.82], shadow);
    } else {
        cr.scale(36.0 * s * p.shadow_scale, 13.0 * s * p.shadow_scale);
        let rgb = [0.05, 0.06, 0.08];
        cr.radial(
            [0.0, 0.0, 0.08, 0.0, 0.0, 1.0],
            &[(0.0, rgb, shadow), (1.0, rgb, 0.0)],
        );
    }
    cr.circle(0.0, 0.0, 1.0);
    cr.fill();
    cr.restore();

    let pad = (98.0 * s).ceil();
    let width = (pad * 2.0).max(64.0) as i32;
    let height = (pad * 2.15).ceil().max(64.0) as i32;
    let [x, y] = [f64::from(width) * 0.5, f64::from(height) * 0.72];
    let project = |point| rig::proj(rig::apply_root(point, p), x, y, s, scene.frame.yaw);
    let head = |lx, ly, lz| {
        let [dx, dy, dz] = rig::rot_pt([lx, ly, lz], p.head_yaw, p.head_pitch, p.head_roll);
        project([p.head[0] + dx, p.head[1] + dy, p.head[2] + dz])
    };
    let tail =
        rig::compute_tail(p, coat).map(|[x, y, z, radius, t]| (project([x, y, z]), radius, t));
    let tail_in_front =
        tail[6..].iter().map(|(pt, _, _)| pt[2]).sum::<f64>() / 7.0 > project(p.pelvis)[2] + 3.0;
    let body = Surface::new(api, width, height)?;
    let gradient = [x - 42.0 * s, y - 78.0 * s, x + 38.0 * s, y + 8.0 * s];
    body.draw(|cr| {
        cr.color(fur, 1.0);
        geometry(cr, scene, &project, &head);
        cr.operator(ATOP);
        if scene.frame.lit {
            cr.linear(
                gradient,
                &[(0.0, light, 0.55), (0.50, fur, 0.0), (1.0, shade, 0.72)],
            );
            cr.paint();
            cr.radial(
                [
                    x - 16.0 * s,
                    y - 54.0 * s,
                    4.0 * s,
                    x,
                    y - 30.0 * s,
                    64.0 * s,
                ],
                &[(0.0, [1.0; 3], 0.25), (1.0, shade, 0.14)],
            );
            cr.paint();
        }
        markings(cr, scene, &project, &head);
        Ok(())
    })?;
    let cat = Surface::new(api, width, height)?;
    cat.draw(|cr| {
        if !tail_in_front {
            draw_tail(cr, scene, &tail);
            if scene.frame.lit {
                cr.operator(ATOP);
                cr.linear(gradient, &[(0.0, [1.0; 3], 0.18), (1.0, [0.0; 3], 0.18)]);
                cr.paint();
                cr.operator(OVER);
            }
        }
        cr.image(&body, 0.0, 0.0);
        cr.paint();
        if tail_in_front {
            draw_tail(cr, scene, &tail);
        }
        Ok(())
    })?;
    cr.save();
    if scene.frame.sticker {
        let silhouette = Surface::new(api, width, height)?;
        silhouette.draw(|cr| {
            cr.color(fur, 1.0);
            for [(a, ra, _), (b, rb, _)] in pairs(&tail) {
                capsule(cr, *a, *b, (ra + rb) * a[3]);
            }
            geometry(cr, scene, &project, &head);
            Ok(())
        })?;
        let outline = Surface::new(api, width, height)?;
        outline.draw(|cr| {
            let thick = (3.4 * s).clamp(2.2, 5.5);
            for i in 0..12 {
                let angle = f64::from(i) / 12.0 * TAU;
                cr.image(&silhouette, angle.cos() * thick, angle.sin() * thick);
                cr.paint();
            }
            cr.operator(IN);
            cr.color(hex_rgb(coat.sticker), 1.0);
            cr.paint();
            Ok(())
        })?;
        for (ox, oy, alpha) in [
            (0.0, 2.0, 0.16),
            (1.0, 1.2, 0.08),
            (-1.0, 1.2, 0.08),
            (0.0, 0.0, 1.0),
        ] {
            cr.image(&outline, cx - x + ox, cy - y + oy);
            cr.paint_alpha(alpha);
        }
    }
    cr.image(&cat, cx - x, cy - y);
    cr.paint();
    cr.restore();
    Ok(())
}

fn pairs<T>(items: &[T]) -> impl Iterator<Item = &[T; 2]> {
    items.windows(2).map(|pair| pair.try_into().unwrap())
}
fn capsule(cr: &Canvas<'_>, a: Point, b: Point, w: f64) {
    cr.cap(1);
    cr.width(w.max(1.0));
    cr.path();
    cr.move_to(a[0], a[1]);
    cr.line_to(b[0], b[1]);
    cr.stroke();
}
fn ellipse(cr: &Canvas<'_>, [x, y, _, _]: Point, rx: f64, ry: f64, angle: f64) {
    cr.save();
    cr.translate(x, y);
    cr.rotate(angle);
    cr.scale(rx, ry);
    cr.circle(0.0, 0.0, 1.0);
    cr.fill();
    cr.restore();
}
fn disk(cr: &Canvas<'_>, [x, y, _, _]: Point, radius: f64) {
    cr.circle(x, y, radius);
    cr.fill();
}

fn draw_tail(cr: &Canvas<'_>, scene: &Scene<'_>, tail: &Tail) {
    let c = scene.frame.coat;
    for (i, [(a, ra, t), (b, rb, _)]) in pairs(tail).enumerate() {
        let color = if *t >= 0.8 {
            c.tail_tip
        } else if c.tail_rings && (0.64..0.72).contains(t) {
            "#595c64"
        } else if *t > 0.45 && *t < 0.78 {
            c.patch_a.unwrap_or(c.fur)
        } else {
            c.fur
        };
        cr.color(hex_rgb(color), 1.0);
        capsule(cr, *a, *b, (ra + rb) * a[3]);
        if c.rosettes && *t > 0.14 && *t < 0.58 && i % 3 == 0 {
            cr.color([0.18, 0.19, 0.22], 0.58);
            disk(cr, *a, (ra * 0.34 * a[3]).max(1.2));
        }
    }
}

fn geometry(
    cr: &Canvas<'_>,
    scene: &Scene<'_>,
    project: &impl Fn([f64; 3]) -> Point,
    head: &impl Fn(f64, f64, f64) -> Point,
) {
    let p = scene.frame.pose;
    let c = scene.frame.coat;
    let [pel, chest, hd] = [p.pelvis, p.chest, p.head].map(project);
    capsule(cr, pel, chest, 30.0 * pel[3]);
    capsule(cr, chest, hd, 24.5 * chest[3]);
    ellipse(cr, pel, 17.5 * pel[3], 15.6 * pel[3], 0.0);
    for ([x, y, z], [px, py, pz, pad, curl], ox, width) in [
        (p.pelvis, p.leg_bl, -9.2, 13.0),
        (p.pelvis, p.leg_br, 9.2, 13.0),
        (p.chest, p.leg_fl, -7.8, 13.4),
        (p.chest, p.leg_fr, 7.8, 14.0),
    ] {
        let sh = project([x + ox, y - 2.0, z]);
        let pw = project([px, py, pz]);
        let knee = [
            lerp(sh[0], pw[0], 0.5) + curl * 1.8 * pw[3],
            lerp(sh[1], pw[1], 0.5) - curl * 2.5 * pw[3],
            0.0,
            0.0,
        ];
        capsule(cr, sh, knee, width * sh[3]);
        capsule(cr, knee, pw, (width + 1.4) * pw[3]);
        if pad > 0.25 {
            ellipse(cr, pw, 9.4 * pw[3], 8.8 * pw[3], 0.0);
        }
    }
    ellipse(
        cr,
        hd,
        (if c.id == "snowmei" { 19.5 } else { 18.2 }) * hd[3],
        16.6 * hd[3],
        0.0,
    );
    for x in [-9.6, 9.6] {
        let ck = head(x, -3.2, 4.2);
        ellipse(cr, ck, 8.8 * ck[3], 7.4 * ck[3], 0.0);
    }
    for (side, pitch, splay) in [
        (-1.0, p.ear_l_pitch, p.ear_l_splay),
        (1.0, p.ear_r_pitch, p.ear_r_splay),
    ] {
        match c.ear_style {
            EarStyle::Round => {
                let b = head(side * 12.8, 10.6 + pitch * 2.0, -0.5);
                let t = head(side * (16.4 + splay * 2.5), 16.8 + pitch * 2.0, -0.6);
                ellipse(
                    cr,
                    [lerp(b[0], t[0], 0.48), lerp(b[1], t[1], 0.48), 0.0, 0.0],
                    7.2 * b[3],
                    6.6 * b[3],
                    0.0,
                );
            }
            EarStyle::Fold => {
                let b = head(side * 12.0, 11.4, 2.0);
                ellipse(cr, b, 7.5 * b[3], 5.0 * b[3], side * 0.5);
            }
            EarStyle::Pointy => {
                let [x, y, _, s] = head(side * 11.0, 11.6 + pitch * 2.0, -1.0);
                let [tx, ty, _, _] = head(side * (14.4 + splay * 3.5), 24.4 + pitch * 3.0, -0.8);
                let r = 7.0 * s;
                cr.path();
                cr.move_to(x - r * 0.72, y + r * 0.38);
                cr.curve_to(
                    x - r * 0.25,
                    ty - r * 0.15,
                    tx,
                    ty - r * 0.18,
                    x + r * 0.80,
                    y + r * 0.32,
                );
                cr.close();
                cr.fill();
            }
        }
    }
}

fn rosette(cr: &Canvas<'_>, [x, y, _, _]: Point, r: f64, rgb: [f64; 3], alpha: f64) {
    cr.color(rgb, alpha);
    for (ox, oy, rr) in [
        (-0.54, -0.44, 0.34),
        (0.50, -0.34, 0.31),
        (-0.28, 0.54, 0.33),
        (0.46, 0.44, 0.28),
    ] {
        disk(cr, [x + ox * r, y + oy * r, 0.0, 0.0], (rr * r).max(0.6));
    }
    cr.color(rgb, alpha * 0.30);
    disk(cr, [x, y, 0.0, 0.0], r * 0.32);
}

fn markings(
    cr: &Canvas<'_>,
    scene: &Scene<'_>,
    project: &impl Fn([f64; 3]) -> Point,
    head: &impl Fn(f64, f64, f64) -> Point,
) {
    let p = scene.frame.pose;
    let c = scene.frame.coat;
    let rim = hex_rgb(c.rim);
    let pel = project(p.pelvis);
    let hd = project(p.head);
    let [x, y, z] = p.pelvis;
    if c.rosettes {
        for (ox, oy, oz, r) in [
            (-14.5, 2.0, 2.0, 5.4),
            (14.5, 2.0, 2.0, 5.4),
            (0.0, 6.0, -14.0, 5.8),
        ] {
            let spot = project([x + ox, y + oy, z + oz]);
            if spot[2] > pel[2] - 6.0 {
                rosette(cr, spot, r * spot[3], rim, 0.50);
            }
        }
    }
    if let Some(patch) = c.patch_b {
        let at = project([x + 10.0, y + 2.0, z]);
        cr.color(hex_rgb(patch), 1.0);
        disk(cr, at, 10.0 * at[3]);
    }
    let facing = head(0.0, 0.0, 16.0)[2] - hd[2];
    for (side, pitch) in [(-1.0, p.ear_l_pitch), (1.0, p.ear_r_pitch)] {
        match c.ear_style {
            EarStyle::Round => {
                let b = head(side * 12.8, 10.6 + pitch * 2.0, -0.5);
                let t = head(side * 16.4, 16.8 + pitch * 2.0, -0.6);
                let [x, y] = [lerp(b[0], t[0], 0.48), lerp(b[1], t[1], 0.48)];
                let r = 6.9 * b[3];
                cr.color(hex_rgb(c.ear_outer), 1.0);
                cr.width((r * 0.25).max(1.2));
                cr.path();
                let (a, b) = if side < 0.0 {
                    (1.05, 1.80)
                } else {
                    (1.20, 1.95)
                };
                cr.arc(x, y, r * 0.84, PI * a, PI * b);
                cr.stroke();
                if facing > -1.0 {
                    cr.color(hex_rgb(c.ear_inner), 1.0);
                    ellipse(cr, [x, y + r * 0.08, 0.0, 0.0], r * 0.52, r * 0.44, 0.0);
                }
            }
            EarStyle::Pointy => {
                let [x, y, _, s] = head(side * 11.0, 11.6 + pitch * 2.0, -1.0);
                let [tx, ty, _, _] = head(side * 14.4, 24.4 + pitch * 3.0, -0.8);
                let r = 6.5 * s;
                let patch = if side < 0.0 { c.patch_a } else { c.patch_b };
                cr.color(hex_rgb(patch.unwrap_or(c.ear_outer)), 0.65);
                cr.path();
                cr.move_to(x - r * 0.65, y + r * 0.28);
                cr.line_to(tx, ty);
                cr.line_to(x + r * 0.68, y + r * 0.24);
                cr.close();
                cr.fill();
                cr.color(hex_rgb(c.ear_inner), 1.0);
                cr.path();
                cr.move_to(x - r * 0.34, y + r * 0.16);
                cr.line_to(lerp(x, tx, 0.72), lerp(y, ty, 0.72));
                cr.line_to(x + r * 0.36, y + r * 0.14);
                cr.close();
                cr.fill();
            }
            EarStyle::Fold => {}
        }
    }
    if let Some(mask) = c.mask {
        let pt = head(0.0, 1.0, 11.5);
        if pt[2] > hd[2] - 2.0 {
            cr.color(hex_rgb(mask), 0.85);
            ellipse(cr, pt, 14.5 * pt[3], 10.2 * pt[3], 0.0);
        }
    }
    if let Some(patch) = c.patch_a {
        let pt = head(-8.0, 6.0, 8.0);
        if pt[2] > hd[2] - 4.0 {
            cr.color(hex_rgb(patch), 1.0);
            disk(cr, pt, 7.8 * pt[3]);
        }
    }
    let back = head(0.0, 1.0, -15.5);
    if c.rosettes && back[2] > hd[2] {
        rosette(cr, back, 6.0 * back[3], rim, 0.50);
    }
    if facing > 0.0 {
        face(cr, scene, hd[2], head);
    }
    if facing > 1.8 {
        let [x, y, _, s] = head(0.0, -14.5, 10.5);
        glow(cr, [x, y], [10.5 * s, 3.2 * s], [0.18, 0.20, 0.24], 0.16);
    }
    let chest_facing = head(0.0, 0.0, 14.0)[2] - hd[2];
    let chest = project(p.chest);
    for [x, y, z, pad, _] in [p.leg_fl, p.leg_fr] {
        if pad <= 0.15 {
            continue;
        }
        let pw = project([x, y, z]);
        if chest_facing <= 2.0 && pw[2] < chest[2] + 1.0 {
            continue;
        }
        beans(cr, pw, hex_rgb(c.pad), scene.frame.lit);
    }
}

fn glow(cr: &Canvas<'_>, [x, y]: [f64; 2], [rx, ry]: [f64; 2], rgb: [f64; 3], a: f64) {
    cr.save();
    cr.translate(x, y);
    cr.scale(rx, ry);
    cr.radial(
        [0.0, 0.0, 0.1, 0.0, 0.0, 1.0],
        &[(0.0, rgb, a), (1.0, rgb, 0.0)],
    );
    cr.circle(0.0, 0.0, 1.0);
    cr.fill();
    cr.restore();
}

fn face(cr: &Canvas<'_>, scene: &Scene<'_>, depth: f64, head: &impl Fn(f64, f64, f64) -> Point) {
    let p = scene.frame.pose;
    let c = scene.frame.coat;
    if c.speckles {
        cr.color([0.32, 0.34, 0.39], 0.88);
        for (x, y) in [
            (-4.8_f64, 12.8),
            (-1.6, 13.4),
            (1.6, 13.4),
            (4.8, 12.8),
            (-6.2, 10.6),
            (-3.1, 11.2),
            (0.0, 11.5),
            (3.1, 11.2),
            (6.2, 10.6),
            (-4.5, 8.8),
            (-1.5, 9.2),
            (1.5, 9.2),
            (4.5, 8.8),
            (-2.8, 7.0),
            (0.0, 7.2),
            (2.8, 7.0),
        ] {
            let pt = head(x, y, 14.2 - x.abs() * 0.25);
            if pt[2] >= depth {
                ellipse(
                    cr,
                    pt,
                    (0.62 * pt[3]).max(0.5),
                    (1.15 * pt[3]).max(0.8),
                    x * 0.04,
                );
            }
        }
    }
    if c.nose_bridge {
        let [x, y, _, s] = head(0.0, -1.2, 15.8);
        glow(cr, [x, y], [4.6 * s, 6.6 * s], [0.35, 0.37, 0.42], 0.30);
    }
    if c.cheek_stripes {
        cr.color(
            hex_rgb(if c.id == "snowmei" { "#40434a" } else { c.rim }),
            1.0,
        );
        for side in [-1.0, 1.0] {
            for j in [0.0, 1.0, 2.0] {
                let pt = head(side * (13.0 + j * 0.3), 1.0 - j * 2.7, 9.6 - j * 0.6);
                if pt[2] > depth - 1.0 {
                    ellipse(cr, pt, 1.85 * pt[3], 0.88 * pt[3], side * (0.18 - j * 0.08));
                }
            }
        }
    }
    for side in [-1.0, 1.0] {
        let pt = head(side * 8.2, 1.6, 13.0);
        if pt[2] - depth >= 1.2 {
            eye(cr, scene, pt, side, depth);
        }
    }
    let [x, y, _, s] = head(0.0, -4.6, 16.5);
    let r = 3.1 * s;
    cr.color(hex_rgb(c.nose), 1.0);
    cr.path();
    cr.move_to(x - r * 1.05, y - r * 0.36);
    cr.curve_to(
        x,
        y - r * 0.88,
        x + r * 0.55,
        y - r * 0.62,
        x + r * 1.05,
        y - r * 0.36,
    );
    cr.curve_to(
        x + r * 0.65,
        y + r * 0.50,
        x + r * 0.25,
        y + r * 0.68,
        x,
        y + r * 0.72,
    );
    cr.curve_to(
        x - r * 0.25,
        y + r * 0.68,
        x - r * 0.65,
        y + r * 0.50,
        x - r * 1.05,
        y - r * 0.36,
    );
    cr.fill();
    let [mx, my, _, ms] = head(0.0, -7.2, 16.0);
    let mouth = hex_rgb(c.mouth);
    cr.save();
    if p.mouth_open > 0.12 {
        cr.translate(mx, my + 0.8 * ms);
        cr.scale(2.8 * ms, (1.5 + p.mouth_open * 2.7) * ms);
        cr.color(hex_rgb(c.tongue), 1.0);
        cr.circle(0.0, 0.0, 1.0);
        cr.fill_preserve();
        cr.color(mouth, 1.0);
        cr.width(0.35);
        cr.stroke();
    } else {
        cr.color(mouth, 1.0);
        cr.width((1.15 * ms).max(1.1));
        cr.cap(1);
        cr.path();
        cr.move_to(x, y + r * 0.65);
        cr.line_to(mx, my - 0.1 * ms);
        cr.move_to(mx - 3.2 * ms, my + 0.7 * ms);
        cr.curve_to(
            mx - 1.9 * ms,
            my + 1.9 * ms,
            mx - 0.8 * ms,
            my + 1.3 * ms,
            mx,
            my - 0.1 * ms,
        );
        cr.curve_to(
            mx + 0.8 * ms,
            my + 1.3 * ms,
            mx + 1.9 * ms,
            my + 1.9 * ms,
            mx + 3.2 * ms,
            my + 0.7 * ms,
        );
        cr.stroke();
    }
    cr.restore();
}

fn eye(cr: &Canvas<'_>, scene: &Scene<'_>, [x, y, z, s]: Point, side: f64, depth: f64) {
    let p = scene.frame.pose;
    let c = scene.frame.coat;
    let r = 4.6 * c.eye_scale * s;
    let xw = lerp(0.55, 1.0, rig::smooth((z - depth - 1.2) / 5.5));
    let ring = hex_rgb(c.eye_ring);
    cr.save();
    cr.color(ring, 1.0);
    if p.eye_dizzy > 0.25 {
        cr.translate(x, y);
        cr.scale(xw, 1.0);
        cr.rotate(p.eye_phase * 1.4 * side);
        cr.width((r * 0.22).max(1.3));
        cr.path();
        for i in 0..22 {
            let t = f64::from(i) / 21.0;
            let a = t * PI * 3.8;
            let radius = t * r * 0.84;
            if i == 0 {
                cr.move_to(a.cos() * radius, a.sin() * radius);
            } else {
                cr.line_to(a.cos() * radius, a.sin() * radius);
            }
        }
        cr.stroke();
    } else if p.eye_happy > 0.4 || p.eye_open < 0.2 {
        let (offset, w, min, radius, start, end) = if p.eye_happy > 0.4 {
            (0.18, 0.26, 1.7, 0.66, 1.15, 1.85)
        } else {
            (-0.08, 0.22, 1.5, 0.62, 0.18, 0.82)
        };
        cr.translate(x, y + r * offset);
        cr.scale(xw, 1.0);
        cr.width((r * w).max(min));
        cr.cap(1);
        cr.path();
        cr.arc(0.0, 0.0, r * radius, PI * start, PI * end);
        cr.stroke();
    } else {
        let lx = p.eye_look_x.clamp(-1.0, 1.0) * r * 0.16;
        let ly = p.eye_look_y.clamp(-1.0, 1.0) * r * 0.15;
        cr.translate(x, y);
        cr.scale(xw, p.eye_open.clamp(0.2, 1.0));
        disk(cr, [0.0; 4], r * 1.02);
        cr.radial(
            [lx - r * 0.2, ly - r * 0.24, r * 0.08, 0.0, 0.0, r],
            &[
                (0.0, hex_rgb(c.eye_inner), 1.0),
                (0.55, hex_rgb(c.eye_outer), 1.0),
                (1.0, ring, 1.0),
            ],
        );
        disk(cr, [0.0; 4], r * 0.89);
        if let Some(pupil) = c.pupil {
            cr.color(hex_rgb(pupil), 1.0);
            ellipse(cr, [lx, ly, 0.0, 0.0], r * 0.55, r * 0.62, 0.0);
        }
        cr.color([1.0; 3], 1.0);
        ellipse(
            cr,
            [lx - r * 0.27, ly - r * 0.27, 0.0, 0.0],
            r * 0.29,
            r * 0.26,
            -0.35,
        );
    }
    cr.restore();
}

fn beans(cr: &Canvas<'_>, [x, y, _, s]: Point, rgb: [f64; 3], lit: bool) {
    let r = 8.4 * s;
    cr.save();
    cr.translate(x, y);
    cr.scale(9.2 * s, 8.6 * s);
    cr.color([0.28, 0.30, 0.35], 0.14);
    cr.width(0.14);
    cr.circle(0.0, 0.0, 1.0);
    cr.stroke();
    cr.restore();
    for (bx, by, rx, ry, angle) in [
        (-0.48, -0.22, 0.19, 0.26, -0.35),
        (-0.17, -0.44, 0.19, 0.27, -0.10),
        (0.17, -0.44, 0.19, 0.27, 0.10),
        (0.48, -0.22, 0.19, 0.26, 0.35),
        (0.0, 0.24, 0.44, 0.34, 0.0),
    ] {
        cr.save();
        cr.translate(x + bx * r, y + by * r);
        cr.rotate(angle);
        cr.scale(rx * r, ry * r);
        cr.color(rgb, 1.0);
        disk(cr, [0.0; 4], 1.0);
        if lit {
            let (x, y, radius, alpha) = if bx == 0.0 {
                (-0.28, -0.34, 0.24, 0.24)
            } else {
                (-0.26, -0.30, 0.26, 0.30)
            };
            cr.color([1.0; 3], alpha);
            disk(cr, [x, y, 0.0, 0.0], radius);
        }
        cr.restore();
    }
}
