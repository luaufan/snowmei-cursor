use crate::{
    gl::Frame,
    paint::{self, Cairo, Scene, Sprite, Surface},
};
use snowmei_core::{
    config::Config,
    rig::{CLIPS, COATS},
    state,
};
use std::{io, path::Path};

pub fn render(path: &Path, cfg: &Config) -> io::Result<()> {
    let api = Cairo::load()?;
    let render_px = (state::size(cfg) * 2.1)
        .round_ties_even()
        .clamp(160.0, 320.0) as i32;
    let mut sprite = Sprite::new(&api, render_px)?;
    let tile = render_px.min(224);
    let columns = 7;
    let surface = Surface::new(&api, columns * tile, 4 * tile)?;
    surface.draw(|cr| {
        cr.color([0.92, 0.92, 0.915], 1.0);
        cr.paint();
        for (i, (clip, coat, label)) in COATS
            .iter()
            .map(|coat| (CLIPS[0], coat, coat.label))
            .chain(
                CLIPS
                    .into_iter()
                    .map(|clip| (clip, paint::coat(cfg), clip.def().label)),
            )
            .enumerate()
        {
            let x = (i % columns as usize) as f64 * f64::from(tile);
            let y = (i / columns as usize) as f64 * f64::from(tile);
            let size = f64::from(tile);
            let phase = if clip.is_swat() { 0.42 } else { 0.38 };
            let time = clip.def().duration * phase;
            let pose = clip.pose(time);
            let scene = Scene {
                frame: Frame {
                    pose: &pose,
                    clip,
                    time,
                    yaw: if clip.is_gait() || clip.is_roll() {
                        -0.85
                    } else {
                        -0.16
                    },
                    coat,
                    lit: cfg.mode != "flat",
                    sticker: cfg.sticker,
                },
                at: [x + size * 0.5, y + size * 0.65],
                scale: size / 148.0,
            };
            sprite.draw(cr, &scene.frame, scene.at, size * 0.94)?;
            if cfg.show_bones {
                scene.bones(cr);
            }
            scene.effects(cr);
            cr.font(14.0, true);
            cr.color([0.18, 0.19, 0.22], 1.0);
            cr.move_to(x + 9.0, y + size - 10.0);
            cr.text(&crate::gtk::cstring(label));
        }
        Ok(())
    })?;
    surface.write(path)
}
