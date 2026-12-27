// Render transparent RGBA studio cutouts of Snowmei from the existing Cycles figurine scene.
// Open the source Cycles figurine scene read-only (never overwrites the source .blend).
// Pass SNOWMEI_BLEND=/path/to/snow_leopard_figurine.blend to re-render cutouts.

const SRC = process.env.SNOWMEI_BLEND || './snow_leopard_figurine.blend';
const OUT = process.env.SNOWMEI_OUT || './assets';

await ba.session.open({ path: SRC });

const scene = C.scene;
scene.render.engine = 'CYCLES';
scene.cycles.device = 'GPU';
scene.cycles.samples = 48;
scene.cycles.use_denoising = true;
scene.render.film_transparent = true;
scene.render.resolution_x = 512;
scene.render.resolution_y = 512;
scene.render.resolution_percentage = 100;
scene.render.image_settings.file_format = 'PNG';
scene.render.image_settings.color_mode = 'RGBA';

// Hide any floor/disc/backdrop objects so cutouts float cleanly on transparent alpha
const hidden = [];
const kept = [];
for (const ob of Array.from(D.objects)) {
  if (ob.type !== 'MESH') continue;
  const n = ob.name.toLowerCase();
  if (n.includes('floor') || n.includes('disc') || n.includes('ground') || n.includes('pedestal') || n.includes('base') || n.includes('plane') || n.includes('backdrop') || n.includes('studio')) {
    ob.hide_render = true;
    ob.hide_viewport = true;
    hidden.push(ob.name);
  } else {
    kept.push(ob.name);
  }
}

const views = [
  { name: 'snowmei_cutout_hero.png', location: [0.68, -1.78, 0.72], target: [0.06, -0.02, 0.36], lens: 58 },
  { name: 'snowmei_cutout_front.png', location: [0.0, -1.90, 0.56], target: [0.03, 0.0, 0.36], lens: 58 },
  { name: 'snowmei_cutout_side_r.png', location: [1.85, -0.35, 0.52], target: [0.0, 0.04, 0.34], lens: 56 },
  { name: 'snowmei_cutout_side_l.png', location: [-1.85, -0.35, 0.52], target: [0.0, 0.04, 0.34], lens: 56 },
];

const results = [];
for (const v of views) {
  const r = await ba.render.frame({
    path: `${OUT}/${v.name}`,
    view: { location: v.location, target: v.target, lens: v.lens },
    device: 'GPU',
    attach: 'none',
  });
  results.push({ name: v.name, mean_luma: r.stats?.mean_luma ?? null });
}

return { hidden, kept, results };
