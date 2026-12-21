// port of: Mindustry-160.8/tools/src/mindustry/tools/Generators.java

//! `Generators`: every derived sprite of the game (autotiles, splashes, bubbles, fluid frames, cliff masks, cracks, block/unit icons,
//! team colors, shallow floors, ore shadows, edges, scorches).
//!
//! Port notes: the Java runs the autotile/cliff work on thread pools; here it runs in order (same files written).

use std::collections::HashMap;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::pixmaps::Pixmaps;
use arc_core::math::angles::Angles;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::math::rand::Rand;
use arc_core::util::log::Log;
use arc_core::util::noise::noise::Noise;
use arc_core::util::noise::ridged::Ridged;
use arc_core::util::noise::simplex::Simplex;
use arc_core::util::noise::voronoi_noise::VoronoiNoise;
use arc_core::math::geom::vector::Vector;
use mindustry::ctype::content::ContentExt;
use mindustry::ctype::content_type::ContentType;
use mindustry::ctype::unlockable_content::UnlockableContent;
use mindustry::game::team::Team;
use mindustry::graphics::block_renderer::BlockRenderer;
use mindustry::graphics::pal::Pal;
use mindustry::type_::liquid::Liquid;
use mindustry::vars::Vars;
use mindustry::world::block::{Block, BlockT};
use mindustry::world::blocks::environment::floor::Floor;
use mindustry::world::blocks::environment::ore_block::OreBlock;
use mindustry::world::blocks::environment::overlay_floor::OverlayFloor;
use mindustry::world::blocks::environment::shallow_liquid::ShallowLiquid;
use mindustry::world::blocks::environment::static_wall::StaticWall;
use mindustry::world::blocks::legacy::legacy_block::LegacyBlock;

use crate::tools::image_packer::*;
use crate::tools::image_tile_generator;

fn as_c(b: &dyn BlockT) -> &dyn mindustry::ctype::content::ContentT {
    b
}

fn as_u(u: &dyn mindustry::type_::unit_type::UnitTypeT) -> &dyn mindustry::ctype::content::ContentT {
    u
}

const MAX_UI_ICON: i32 = 128;

fn fluid(gas: bool, x: f64, y: f64, frame: f32) -> f32 {
    let keyframes = if gas { 4 } else { 3 };

    // interpolate between the current two keyframes
    let cur_frame = (frame * keyframes as f32) as i32;
    let next_frame = (cur_frame + 1) % keyframes;
    let progress = (frame * keyframes as f32) % 1.0;

    if gas {
        let min = 0.56f32;
        let interpolated = Mathf::lerp(gas_frame(x, y, cur_frame) as f32, gas_frame(x, y, next_frame) as f32, progress);
        min + (1.0 - min) * interpolated
    } else {
        // liquids
        let min = 0.84f32;
        let (rx, ry) = ((x + frame as f64 * 32.0) % 32.0, (y + frame as f64 * 32.0) % 32.0);
        let interpolated = liquid_frame(rx, ry, 2) as f32;
        // only two colors here
        min + if interpolated >= 0.3 { 1.0 - min } else { 0.0 }
    }
}

fn gas_frame(x: f64, y: f64, frame: i32) -> f64 {
    let s = 31.0;
    // calculate random space offsets for the frame cutout
    let (ox, oy) = (Mathf::random_seed_max(frame as i64, 200_000.0) as f64, Mathf::random_seed_max(frame as i64, 200_000.0) as f64);
    let (scale, second) = (21.0, 0.3);
    (Simplex::raw_tiled(x, y, ox, oy, s, s, scale) + Simplex::raw_tiled(x, y, ox, oy, s, s, scale / 1.5) * second) / (1.0 + second)
}

fn liquid_frame(x: f64, y: f64, frame: i32) -> f64 {
    let s = 31.0;
    // calculate random space offsets for the frame cutout
    let (ox, oy) = (Mathf::random_seed_max(frame as i64, 1.0) as f64, Mathf::random_seed_max(frame as i64, 1.0) as f64);
    let (scale, second) = (26.0, 0.5);
    (Simplex::raw_tiled(x, y, ox, oy, s, s, scale) + Simplex::raw_tiled(x, y, ox, oy, s, s, scale / 1.5) * second) / (1.0 + second)
}

fn int_color(c: Color) -> i32 {
    c.rgba()
}

/// `run()`
pub fn run() {
    let mut gens: HashMap<String, Pixmap> = HashMap::new();

    generate("autotiles", || {
        for block in Vars::content().blocks() {
            let b = Block::of(block);
            let floor = as_c(block).find_class::<Floor>();
            let is_auto_floor = b.is_floor() && floor.is_some_and(|f| f.autotile.get());
            let is_auto_wall = as_c(block).find_class::<StaticWall>().is_some_and(|w| w.autotile.get());
            if !(is_auto_floor || is_auto_wall) {
                continue;
            }
            let variants = match floor {
                Some(f) if f.autotile_variants.get() > 1 => f.autotile_variants.get(),
                _ => 1,
            };
            for v in 0..variants {
                let base_path = Fi::new(&format!(
                    "../../../assets-raw/sprites_out/blocks/environment/{}-autotile{}.png",
                    b.name,
                    if variants <= 1 { String::new() } else { (v + 1).to_string() }
                ));
                let icon_path = base_path.parent().child(&format!("{}.png", b.name));

                if base_path.exists() {
                    if v == 0 {
                        // save the bottom right region as the "main" sprite for previews
                        let mut out = Pixmap::new_file(&base_path);
                        let cropped = out.crop(32, 32, 32, 32);
                        if !icon_path.exists() {
                            icon_path.write_png(&cropped);
                        }
                        out.dispose();
                        gens.insert(b.name.clone(), cropped);
                    }

                    let tile_name = format!("{}{}", b.name, if variants <= 1 { String::new() } else { format!("-{}", v + 1) });
                    if let Err(e) = image_tile_generator::generate(&base_path, &tile_name, &Fi::new("../../../assets-raw/sprites_out/blocks/environment")) {
                        Log::err("Failed to autotile: @ (@)", &[&b.name, &e]);
                    }
                    // the raw autotile source image must never be included, it isn't useful
                    base_path.delete();
                } else {
                    Log::warn("Autotile block '@' not found: @", &[&b.name, &base_path.absolute_path()]);
                }
            }
        }
    });

    generate("splashes", || {
        let frames = 12;
        let size = 32;
        for i in 0..frames {
            let fin = i as f32 / frames as f32;
            let fout = 1.0 - fin;
            let stroke = 3.5 * fout;
            let radius = (size as f32 / 2.0) * fin;

            let mut pixmap = Pixmap::new(size, size);

            for x in 0..pixmap.width {
                for y in 0..pixmap.height {
                    let dst = Mathf::dst(x as f32, y as f32, size as f32 / 2.0, size as f32 / 2.0);
                    if (dst - radius).abs() <= stroke {
                        pixmap.set_color(x, y, &Color::white);
                    }
                }
            }

            Fi::get(&format!("splash-{i}.png")).write_png(&pixmap);

            pixmap.dispose();
        }
    });

    generate("bubbles", || {
        let frames = 16;
        let size = 40;
        for i in 0..frames {
            let fin = i as f32 / frames as f32;
            let fout = 1.0 - fin;
            let stroke = 3.5 * fout;
            let radius = (size as f32 / 2.0) * fin;
            let shinelen = radius / 2.5;
            let shinerad = stroke * 1.5 + 0.3;
            let shinex = size as f32 / 2.0 + shinelen / std::f32::consts::SQRT_2;
            let shiney = size as f32 / 2.0 - shinelen / std::f32::consts::SQRT_2;

            let mut pixmap = Pixmap::new(size, size);

            for x in 0..pixmap.width {
                for y in 0..pixmap.height {
                    let dst = Mathf::dst(x as f32, y as f32, size as f32 / 2.0, size as f32 / 2.0);
                    if (dst - radius).abs() <= stroke || Mathf::within(x as f32, y as f32, shinex, shiney, shinerad) {
                        pixmap.set_color(x, y, &Color::white);
                    }
                }
            }

            Fi::get(&format!("bubble-{i}.png")).write_png(&pixmap);

            pixmap.dispose();
        }
    });

    generate("gas-frames", || {
        let frames = Liquid::animationFrames;
        let stencils = ["fluid"];
        let types = ["liquid", "gas"];

        for (type_index, type_) in types.iter().enumerate() {
            let gas = type_index == 1;
            for region in stencils {
                let base = get(region);

                for i in 0..frames {
                    let frame = i as f32 / frames as f32;

                    let mut copy = base.copy();
                    for x in 0..copy.width {
                        for y in 0..copy.height {
                            if copy.get_a(x, y) > 128 {
                                copy.set_raw(x, y, Color::rgba8888_f(1.0, 1.0, 1.0, fluid(gas, x as f64, y as f64, frame)));
                            }
                        }
                    }
                    save(&copy, &format!("{region}-{type_}-{i}"));
                }
            }
        }
    });

    generate("cliffs", || {
        let size = 64usize;
        let dark = int_color(*Color::rgbaf(0.5, 0.5, 0.6, 1.0).mul_f(0.98));
        let mid = Color::lightGray.rgba();

        let images: Vec<Pixmap> = (0..8).map(|i| Pixmap::new_file(&path_of(&Core::atlas().find(&format!("cliff{i}"))))).collect();

        for bi in i8::MIN as i32..=i8::MAX as i32 {
            let mut color = Color::new();
            let mut result = Pixmap::new(size as i32, size as i32);
            let mut mask = vec![vec![0u8; size]; size];

            let val: i32 = if (bi & 0xff) == 128 { 128 } else { bi as i8 as i32 };
            // check each bit/direction
            for j in 0..8 {
                if (val & (1 << j)) != 0 {
                    if j % 2 == 1 && (((val & (1 << (j + 1))) != 0) != ((val & (1 << (j - 1))) != 0)) {
                        continue;
                    }

                    let image = &images[j as usize];
                    for x in 0..image.width {
                        for y in 0..image.height {
                            color.set_rgba8888(image.get_raw(x, y));
                            if color.a > 0.1 {
                                // white -> bit 1 -> top
                                // black -> bit 2 -> bottom
                                mask[x as usize][y as usize] |= if color.r > 0.5 { 1 } else { 2 };
                            }
                        }
                    }
                }
            }

            for x in 0..size as i32 {
                for y in 0..size as i32 {
                    let mut m = mask[x as usize][y as usize];
                    if m != 0 {
                        // mid
                        if m == 3 {
                            // find nearest non-mid color
                            let mut best = 0u8;
                            let mut best_dst = 0f32;
                            let mut found = false;
                            // expand search range until found
                            let mut rad = 9;
                            while rad < 64 {
                                for cx in std::cmp::max(x - rad, 0)..=std::cmp::min(x + rad, size as i32 - 1) {
                                    for cy in std::cmp::max(y - rad, 0)..=std::cmp::min(y + rad, size as i32 - 1) {
                                        let nval = mask[cx as usize][cy as usize];
                                        if nval == 1 || nval == 2 {
                                            let dst2 = Mathf::dst2(cx as f32, cy as f32, x as f32, y as f32);
                                            if dst2 <= (rad * rad) as f32 && (!found || dst2 < best_dst) {
                                                best = nval;
                                                best_dst = dst2;
                                                found = true;
                                            }
                                        }
                                    }
                                }
                                rad += 7;
                            }

                            if found {
                                m = best;
                            }
                        }

                        result.set_raw(x, y, if m == 1 { Color::white.rgba() } else if m == 2 { dark } else { mid });
                    }
                }
            }

            Fi::get(&format!("../blocks/environment/cliffmask{}.png", val & 0xff)).write_png(&result);
        }
    });

    generate("cracks", || {
        for size in 1..=BlockRenderer::maxCrackSize {
            let dim = size * 32;
            let steps = BlockRenderer::crackRegions;
            for i in 0..steps {
                let fract = i as f32 / steps as f32;

                let mut image = Pixmap::new(dim, dim);
                for x in 0..dim {
                    for y in 0..dim {
                        let dst = Mathf::dst(x as f32 / dim as f32, y as f32 / dim as f32, 0.5, 0.5) * 2.0;
                        if dst < 1.2 && Ridged::noise2d_octaves(1, x as f64, y as f64, 3, 1.0 / 40.0) - dst * (1.0 - fract) > 0.16 {
                            image.set_raw(x, y, Color::white.rgba());
                        }
                    }
                }

                let mut output = Pixmap::new(image.width, image.height);
                let rad = 3;

                // median filter
                for x in 0..output.width {
                    for y in 0..output.height {
                        let (mut whites, mut clears) = (0, 0);
                        for cx in -rad..rad {
                            for cy in -rad..rad {
                                let wx = Mathf::clamp_int(cx + x, 0, output.width - 1);
                                let wy = Mathf::clamp_int(cy + y, 0, output.height - 1);
                                let color = image.get_raw(wx, wy);
                                if (color & 0xff) > 127 {
                                    whites += 1;
                                } else {
                                    clears += 1;
                                }
                            }
                        }
                        output.set_raw(x, y, if whites >= clears { Color::white.rgba() } else { 0 });
                    }
                }

                Fi::get(&format!("../rubble/cracks-{size}-{i}.png")).write_png(&output);
            }
        }
    });

    generate("block-icons", || {
        let mut colors = Pixmap::new(Vars::content().blocks().len() as i32, 1);

        for block in Vars::content().blocks() {
            let b = Block::of(block);
            if b.is_air() || as_c(block).find_class::<mindustry::world::blocks::construct_block::ConstructBlock>().is_some() || as_c(block).find_class::<OreBlock>().is_some() || as_c(block).find_class::<LegacyBlock>().is_some() {
                continue;
            }

            let mut to_outline: Vec<TextureRegion> = Vec::new();
            b.get_regions_to_outline(&mut to_outline);

            let regions = b.get_generated_icons();

            for region in b.make_icon_regions() {
                let name = region.as_atlas().name.clone();
                save(&get_region(&region).outline_color(&b.outline_color.get(), b.outline_radius.get()), &format!("{name}-outline"));
            }

            let mut shard_team_top: Option<Pixmap> = None;

            if b.team_region.borrow().found() {
                let teamr = get_region(&b.team_region.borrow());

                for team in Team::all().iter().flatten() {
                    if team.has_palette.get() {
                        let mut out = Pixmap::new(teamr.width, teamr.height);
                        for x in 0..teamr.width {
                            for y in 0..teamr.height {
                                let color = teamr.get_raw(x, y);
                                let index: i32 = if color == 0xffffffffu32 as i32 { 0 } else if color == 0xdcc6c6ffu32 as i32 { 1 } else if color == 0x9d7f7fffu32 as i32 { 2 } else { -1 };
                                out.set_raw(x, y, if index == -1 { teamr.get_raw(x, y) } else { team.palettei[index as usize].get() });
                            }
                        }
                        save(&out, &format!("{}-team-{}", b.name, team.name.borrow()));

                        if std::ptr::eq(*team, Team::sharded()) {
                            shard_team_top = Some(out);
                        }
                    }
                }
            }

            for region in &to_outline {
                let pix = get_region(region).outline_color(&b.outline_color.get(), b.outline_radius.get());
                save(&pix, &format!("{}-outline", region.as_atlas().name));
            }

            if regions.is_empty() {
                continue;
            }

            let r: Result<(), ()> = (|| {
                let mut last: Option<Pixmap> = None;
                if b.outline_icon.get() {
                    let idx = if b.outlined_icon.get() >= 0 { b.outlined_icon.get() as usize } else { regions.len() - 1 };
                    let region = &regions[idx];
                    let base = get_region(region);
                    let mut out = base.outline_color(&b.outline_color.get(), b.outline_radius.get());

                    // do not run for legacy ones
                    if b.outlined_icon.get() >= 0 {
                        // prevents the regions above from being ignored/invisible/etc
                        for i in (b.outlined_icon.get() as usize + 1)..regions.len() {
                            out.draw_blend(&get_region(&regions[i]), true);
                        }
                    }
                    last = Some(out);

                    path_of(region).delete();

                    // 1 pixel of padding to prevent edges with linear filtering
                    let padding = 1;
                    let mut padded = Pixmap::new(base.width + padding * 2, base.height + padding * 2);
                    padded.draw_at(&base, padding, padding);
                    let padded = padded.outline_color(&b.outline_color.get(), b.outline_radius.get());

                    save(&padded, &region.as_atlas().name);
                }

                let image: Pixmap;

                if regions[0].found() {
                    let mut img = get_region(&regions[0]);

                    let mut i = 0;
                    for region in &regions {
                        i += 1;
                        match &last {
                            Some(l) if i == regions.len() => img.draw_blend(l, true),
                            _ => img.draw_blend(&get_region(region), true),
                        }

                        // draw shard (default team top) on top of first sprite
                        let sharded_region = b.team_regions.borrow().get(Team::sharded().id as usize).cloned();
                        if sharded_region.as_ref().is_some_and(|sr| arc_core::graphics::g2d::texture_atlas::same_region(Some(sr), Some(region))) {
                            if let Some(top) = &shard_team_top {
                                img.draw_blend(top, true);
                            }
                        }
                    }

                    let first_is_block = regions.len() == 1 && arc_core::graphics::g2d::texture_atlas::same_region(Some(&regions[0]), Some(&Core::atlas().find(&b.name)));
                    if !(first_is_block && shard_team_top.is_none()) {
                        save(&img, &format!("block-{}-full", b.name));
                    }

                    save_scaled(&img, &format!("../ui/block-{}-ui", b.name), std::cmp::min(img.width, MAX_UI_ICON));
                    image = img;
                } else if let Some(g) = gens.get(&b.name) {
                    image = g.copy();
                } else {
                    return Ok(());
                }

                let mut has_empty = false;
                let mut average = Color::new();
                let mut c = Color::new();
                let mut asum = 0f32;
                for x in 0..image.width {
                    for y in 0..image.height {
                        c.set_rgba8888(image.get(x, y));
                        average.r += c.r * c.a;
                        average.g += c.g * c.a;
                        average.b += c.b * c.a;
                        asum += c.a;
                        if c.a < 0.9 {
                            has_empty = true;
                        }
                    }
                }

                average.mul_f(1.0 / asum);

                if as_c(block).find_class::<Floor>().is_some_and(|f| !f.wall_ore.get()) {
                    average.mul_f(0.77);
                } else {
                    average.mul_f(1.1);
                }
                // encode square sprite in alpha channel
                average.a = if has_empty { 0.1 } else { 1.0 };
                colors.set_raw(as_c(block).find_class::<mindustry::ctype::content::Content>().unwrap().id.get() as i32, 0, average.rgba());
                Ok(())
            })();
            let _ = r;
        }

        save(&colors, "../../../assets/sprites/block_colors");
    });

    generate("shallows", || {
        for block in Vars::content().blocks() {
            let Some(floor) = as_c(block).find_class::<ShallowLiquid>() else { continue };
            let overlay = get_region(&Block::of(floor.liquid_base.get().unwrap()).region.borrow());
            let mut index = 0;
            let floor_base = Block::of(floor.floor_base.get().unwrap());
            let variants: Vec<TextureRegion> = floor_base.variant_regions.borrow().clone();
            for region in variants {
                let mut res = get_region(&region).copy();
                for x in 0..res.width {
                    for y in 0..res.height {
                        res.set(x, y, Pixmap::blend((overlay.get_raw(x, y) & 0xffffff00u32 as i32) | (floor.liquid_opacity.get() * 255.0) as i32, res.get_raw(x, y)));
                    }
                }

                index += 1;
                let name = format!("{}{}", Block::of(block).name, index);
                save(&res, &format!("../blocks/environment/{name}"));

                gens.insert(Block::of(block).name.clone(), res);
            }
        }
    });

    generate("item-icons", || {
        let mut all: Vec<&'static dyn mindustry::ctype::content::ContentT> = Vec::new();
        all.extend(Vars::content().get_by(ContentType::item).iter().copied());
        all.extend(Vars::content().get_by(ContentType::liquid).iter().copied());
        all.extend(Vars::content().get_by(ContentType::status).iter().copied());
        for item in all {
            let u = item.find_class::<UnlockableContent>().unwrap();
            let is_status = item.get_content_type() == ContentType::status;
            if is_status && !has(&format!("{}-{}", item.get_content_type().name(), u.name)) {
                continue;
            }

            let mut base = get(&format!("{}-{}", item.get_content_type().name(), u.name));
            // tint status effect icon color
            if is_status {
                let stat = item.find_class::<mindustry::type_::status_effect::StatusEffect>().unwrap();
                let rgba = stat.color.get().rgba();
                for x in 0..base.width {
                    for y in 0..base.height {
                        let v = Color::muli(base.get_raw(x, y), rgba);
                        base.set_raw(x, y, v);
                    }
                }

                // outline the image
                let mut container = Pixmap::new(base.width + 6, base.height + 6);
                container.draw_at_blend(&base, 3, 3, true);
                base = container.outline_color(&Pal::gray, 3);
            }

            save(&base, &format!("../ui/{}-{}-ui", item.get_content_type().name(), u.name));
        }
    });

    generate("sector-icons", || {
        for item in Vars::content().sectors() {
            let name = item.unlockable.name.clone();
            if !has(&format!("sector-{name}")) {
                continue;
            }

            let base = get(&format!("sector-{name}"));
            let mut container = Pixmap::new(base.width + 10, base.height + 10);
            container.draw_at_blend(&base, 5, 5, true);

            replace_path(&format!("../ui/sector-{name}"), &format!("sector-{name}"), &container.outline_color(&Pal::darkerGray, 5));
        }
    });

    generate("team-icons", || {
        for team in Team::all().iter().flatten() {
            if has(&format!("team-{}", team.name.borrow())) {
                let rgba = if std::ptr::eq(*team, Team::derelict()) { Color::value_of("b7b8c9").rgba() } else { team.color.get().rgba() };
                let mut base = get(&format!("team-{}", team.name.borrow()));
                for x in 0..base.width {
                    for y in 0..base.height {
                        let v = Color::muli(base.get_raw(x, y), rgba);
                        base.set_raw(x, y, v);
                    }
                }

                delete(&format!("team-{}", team.name.borrow()));
                save(&base.outline_color(&Pal::gray, 3), &format!("../ui/team-{}", team.name.borrow()));
            }
        }
    });

    // "all-icons" is an unfinished experiment in the Java (`if(false)`): it is not run.

    generate("unit-icons", || {
        for unit in Vars::content().units() {
            let type_ = as_u(unit).find_class::<mindustry::type_::unit_type::UnitType>().unwrap();
            if type_.internal.get() && !type_.internal_generate_sprites.get() {
                continue; // internal hidden units don't generate
            }
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unit_icon(type_)));
            if let Err(e) = r {
                let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                if msg.starts_with("IllegalArgumentException") {
                    Log::err("WARNING: Skipping unit @: @", &[&type_.name, &msg]);
                } else {
                    std::panic::resume_unwind(e);
                }
            }
        }
    });

    generate("ore-icons", || {
        for block in Vars::content().blocks() {
            let Some(ore) = as_c(block).find_class::<OreBlock>() else { continue };
            let b = Block::of(block);
            let shadow_color = Color::rgba8888_f(0.0, 0.0, 0.0, 0.3);

            for i in 0..b.variants.get() {
                // get base image to draw on
                let base = get_region(&b.variant_regions.borrow()[i as usize]);
                let mut image = base.copy();

                let offset = image.width / Vars::tilesize - 1;

                for x in 0..image.width {
                    for y in offset..image.height {
                        // draw semi transparent background
                        if base.get_a(x, y - offset) != 0 {
                            image.set_raw(x, y, Pixmap::blend(shadow_color, base.get_raw(x, y)));
                        }
                    }
                }

                image.draw_blend(&base, true);

                replace_region(&b.variant_regions.borrow()[i as usize], &image);

                save(&image, &format!("../blocks/environment/{}{}", b.name, i + 1));

                save(&image, &format!("block-{}-full", b.name));
                save(&image, &format!("../ui/block-{}-ui", b.name));
            }
            let _ = ore;
        }
    });

    generate("edges", || {
        for block in Vars::content().blocks() {
            let Some(floor) = as_c(block).find_class::<Floor>() else { continue };
            let b = Block::of(block);
            if as_c(block).find_class::<OverlayFloor>().is_some() || b.is_air() {
                continue;
            }

            let is_own_group = mindustry::ctype::content::same(floor.blend_group(), block);
            if has(&format!("{}-edge", b.name)) || !is_own_group || !floor.draw_edge_out.get() {
                continue;
            }

            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let image = match gens.get(&b.name) {
                    Some(i) => i.copy(),
                    None => get_region(&b.get_generated_icons()[0]),
                };
                let edge = get("edge-stencil");
                let mut result = Pixmap::new(edge.width, edge.height);

                for x in 0..edge.width {
                    for y in 0..edge.height {
                        result.set(x, y, Color::muli(edge.get_raw(x, y), image.get(x % image.width, y % image.height)));
                    }
                }

                save(&result, &format!("../blocks/environment/{}-edge", b.name));
            }));
            if r.is_err() {
                Log::err("Failed to generate edge for @", &[&b.name]);
            }
        }
    });

    generate("scorches", || {
        for size in 0..10 {
            for i in 0..3 {
                let mut sgen = ScorchGenerator::new();
                let multiplier = 30.0f64;
                let ss = size as f64 * multiplier / 20.0;

                sgen.seed = Mathf::random_int(100000);
                sgen.size += (size as f64 * multiplier) as i32;
                sgen.scale = (sgen.size as f32 / 80.0 * 18.0) as f64;
                // sgen.nscl -= size * 0.2f;
                sgen.octaves += ss / 3.0;
                sgen.pers += ss / 10.0 / 5.0;

                sgen.scale += Mathf::range(3.0) as f64;
                sgen.scale -= ss * 2.0;
                sgen.nscl -= Mathf::random_f(1.0) as f64;

                let mut out = sgen.generate();
                let mut median = Pixmaps::median(&out, 2, 0.75);
                Fi::get(&format!("../rubble/scorch-{size}-{i}.png")).write_png(&median);
                out.dispose();
                median.dispose();
            }
        }
    });
}

/// The body of the Java `unit-icons` lambda for one unit type.
fn unit_icon(type_: &mindustry::type_::unit_type::UnitType) {
    use mindustry::type_::weapon::WeaponT;

    let mut outlined: std::collections::HashSet<String> = std::collections::HashSet::new();

    let sample = (type_.constructor.get().expect("NullPointerException: no constructor"))().rc_unitc().expect("not a unit");

    let (oc, orad) = (type_.outline_color.get(), type_.outline_radius.get());
    let outline = |i: &Pixmap| i.outline_color(&oc, 3);
    let outliner = |t: &TextureRegion| {
        if t.found() {
            replace_region(t, &outline(&get_region(t)));
        }
    };

    let mut to_outline: Vec<TextureRegion> = Vec::new();
    type_.get_regions_to_outline(&mut to_outline);

    for region in &to_outline {
        let pix = get_region(region).outline_color(&oc, orad);
        save(&pix, &format!("{}-outline", region.as_atlas().name));
    }

    let mut all_parts: Vec<&'static dyn mindustry::entities::part::draw_part::DrawPartT> = Vec::new();

    fn iter(seq: &[&'static dyn mindustry::entities::part::draw_part::DrawPartT], all: &mut Vec<&'static dyn mindustry::entities::part::draw_part::DrawPartT>) {
        for part in seq {
            all.push(*part);
            if let Some(rp) = part.find_class::<mindustry::entities::part::region_part::RegionPart>() {
                iter(&rp.children.borrow(), all);
            }
        }
    }
    iter(&type_.parts.borrow(), &mut all_parts);

    for part in &all_parts {
        if let Some(rp) = part.find_class::<mindustry::entities::part::region_part::RegionPart>() {
            if rp.replace_outline.get() {
                for r in rp.regions.borrow().iter() {
                    outliner(r);
                }
            }
        }
    }

    let mut weapons: Vec<&'static dyn WeaponT> = type_.weapons.borrow().clone();
    for w in &weapons {
        w.load();
    }
    weapons.retain(|w| w.weapon().region.borrow().found());

    for weapon in &weapons {
        let w = weapon.weapon();
        let wname = w.name.borrow().clone();
        if outlined.insert(wname.clone()) && has(&wname) {
            // only non-top weapons need separate outline sprites (this is mostly just mechs)
            if !w.top.get() || w.parts.borrow().iter().any(|p| p.draw_part().under.get()) {
                save(&outline(&get(&wname)), &format!("{wname}-outline"));
            } else {
                // replace weapon with outlined version, no use keeping standard around
                outliner(&w.region.borrow());
            }
        }
    }

    // generate tank animation
    if sample.as_tankc().is_some() {
        let pix = get_region(&type_.tread_region.borrow());

        for (r, tread_rect) in type_.tread_rects.borrow().iter().enumerate() {
            // slice is always 1 pixel wide
            let slice = pix.crop((tread_rect.x + pix.width as f32 / 2.0) as i32, (tread_rect.y + pix.height as f32 / 2.0) as i32, 1, tread_rect.height as i32);
            let frames = type_.tread_frames.get();
            for i in 0..frames {
                let pull_offset = type_.tread_pull_offset.get();
                let mut frame = Pixmap::new(slice.width, slice.height);
                for y in 0..slice.height {
                    let mut idx = y + i;
                    if idx >= slice.height {
                        idx -= slice.height;
                        idx += pull_offset;
                        idx = Mathf::mod_int(idx, slice.height);
                    }

                    frame.set_raw(0, y, slice.get_raw(0, idx));
                }
                save(&frame, &format!("{}-treads{}-{}", type_.name, r, i));
            }
        }
    }

    outliner(&type_.joint_region.borrow());
    outliner(&type_.foot_region.borrow());
    outliner(&type_.leg_base_region.borrow());
    outliner(&type_.base_joint_region.borrow());
    if sample.as_legsc().is_some() {
        outliner(&type_.leg_region.borrow());
    }
    if sample.as_tankc().is_some() {
        outliner(&type_.tread_region.borrow());
    }

    // TODO: for drawBody false, an empty pixmap is used; this is a hack
    let mut image = if type_.segments.get() > 0 {
        get_region(&type_.segment_regions.borrow()[0])
    } else if type_.draw_body.get() {
        outline(&get_region(&type_.preview_region.borrow()))
    } else {
        Pixmap::new(1, 1)
    };

    let weapon_region = |weapon: &dyn WeaponT| -> Pixmap {
        let w = weapon.weapon();
        if Core::atlas().has(&format!("{}-preview", w.name.borrow())) {
            get(&format!("{}-preview", w.name.borrow()))
        } else {
            get_region(&w.region.borrow())
        }
    };
    let draw_weapon = |image: &mut Pixmap, weapon: &dyn WeaponT, pixmap: &Pixmap| {
        let w = weapon.weapon();
        let reg = w.region.borrow();
        let src = if w.flip_sprite.get() { pixmap.flip_x() } else { pixmap.copy() };
        image.draw_at_blend(
            &src,
            (w.x.get() / Draw::scl() + image.width as f32 / 2.0 - reg.width as f32 / 2.0) as i32,
            (-w.y.get() / Draw::scl() + image.height as f32 / 2.0 - reg.height as f32 / 2.0) as i32,
            true,
        );
    };

    let mut any_under = false;

    // draw each extra segment on top before it is saved as outline
    if sample.as_crawlc().is_some() {
        for i in 0..type_.segments.get() {
            let seg = type_.segment_regions.borrow()[i as usize].clone();
            save(&outline(&get_region(&seg)), &format!("{}-segment-outline{}", type_.name, i));

            if i > 0 {
                draw_center(&mut image, &get_region(&seg));
            }
        }
        save(&image, &type_.name);
    }

    // outline is currently never needed, although it could theoretically be necessary
    if type_.needs_body_outline() {
        save(&image, &format!("{}-outline", type_.name));
    } else if type_.segments.get() == 0 && type_.draw_body.get() {
        replace(&type_.name, &outline(&get_region(&type_.region.borrow())));
    }

    // draw weapons that are under the base
    for weapon in weapons.iter().filter(|w| w.weapon().layer_offset.get() < 0.0) {
        draw_weapon(&mut image, *weapon, &outline(&weapon_region(*weapon)));
        any_under = true;
    }

    // draw over the weapons under the image
    if any_under {
        image.draw_blend(&outline(&get_region(&type_.preview_region.borrow())), true);
    }

    // draw treads
    if sample.as_tankc().is_some() {
        let treads = outline(&get_region(&type_.tread_region.borrow()));
        image.draw_at_blend(&treads, image.width / 2 - treads.width / 2, image.height / 2 - treads.height / 2, true);
        image.draw_blend(&get_region(&type_.preview_region.borrow()), true);
    }

    // draw mech parts
    if sample.as_mechc().is_some() {
        draw_center(&mut image, &get_region(&type_.base_region.borrow()));
        draw_center(&mut image, &get_region(&type_.leg_region.borrow()));
        draw_center(&mut image, &get_region(&type_.leg_region.borrow()).flip_x());
        image.draw_blend(&get_region(&type_.preview_region.borrow()), true);
    }

    // draw weapon outlines on base
    for weapon in &weapons {
        // skip weapons under unit
        if weapon.weapon().layer_offset.get() < 0.0 {
            continue;
        }

        draw_weapon(&mut image, *weapon, &outline(&weapon_region(*weapon)));
    }

    // draw base region on top to mask weapons
    if type_.draw_cell.get() {
        image.draw_blend(&get_region(&type_.preview_region.borrow()), true);
    }

    let cell_color = |c: i32| -> i32 {
        if c == 0xffffffffu32 as i32 {
            0xffa664ffu32 as i32
        } else if c == 0xdcc6c6ffu32 as i32 || c == 0xdcc5c5ffu32 as i32 {
            0xd06b53ffu32 as i32
        } else {
            0
        }
    };

    if type_.draw_cell.get() {
        let base_cell = get_region(&type_.cell_region.borrow());
        let mut cell = base_cell.copy();

        // replace with 0xffd37fff : 0xdca463ff for sharded colors?
        cell.replace(|c| cell_color(c));

        image.draw_at_blend(&cell, image.width / 2 - cell.width / 2, image.height / 2 - cell.height / 2, true);
    }

    for weapon in &weapons {
        let w = weapon.weapon();
        // skip weapons under unit
        if w.layer_offset.get() < 0.0 {
            continue;
        }

        let reg = weapon_region(*weapon);
        let wep_reg = if w.top.get() { outline(&reg) } else { reg };

        draw_weapon(&mut image, *weapon, &wep_reg);

        if w.cell_region.borrow().found() {
            let mut weapon_cell = get_region(&w.cell_region.borrow());
            weapon_cell.replace(|c| cell_color(c));
            draw_weapon(&mut image, *weapon, &weapon_cell);
        }
    }

    // TODO I can save a LOT of space by not creating a full icon.
    if type_.generate_full_icon.get() {
        save(&image, &format!("unit-{}-full", type_.name));
    }

    let mut rand = Rand::new();
    rand.set_seed(arc_core::rt::java::string_hash(&type_.name) as i64);

    // generate random wrecks

    let splits = 3;
    let degrees = rand.random(360.0);
    let offset_range = std::cmp::max(image.width, image.height) as f32 * 0.15;
    let mut offset = Vec2::new(1.0, 1.0);
    offset.rotate(rand.random(360.0));
    let len = rand.random_range(0.0, offset_range);
    offset.set_length(len);
    offset.add_xy(image.width as f32 / 2.0, image.height as f32 / 2.0);

    let mut wrecks: Vec<Pixmap> = (0..splits).map(|_| Pixmap::new(image.width, image.height)).collect();

    let mut vn = VoronoiNoise::new(type_.unlockable.content.id.get() as i64, true);

    for x in 0..image.width {
        for y in 0..image.height {
            // add darker cracks on top
            let r_value = Ridged::noise2d_octaves(1, x as f64, y as f64, 3, (1.0f32 / (20.0f32 + image.width as f32 / 8.0f32)) as f64).max(0.0) > 0.16;
            // cut out random chunks with voronoi
            let vval = vn.noise(x as f64, y as f64, (1.0f32 / (14.0f32 + image.width as f32 / 40.0f32)) as f64) > 0.47;

            let dst = offset.dst_xy(x as f32, y as f32);
            // distort edges with random noise
            let noise = Noise::raw_noise((dst / (9.0 + image.width as f32 / 70.0)) as f64) as f32 * (60.0 + image.width as f32 / 30.0);
            let section = Mathf::clamp(Mathf::mod_(Vec2::new(x as f32 - offset.x, y as f32 - offset.y).angle() + noise + degrees, 360.0) / 360.0 * splits as f32, 0.0, (splits - 1) as f32) as usize;
            if !vval {
                wrecks[section].set_raw(x, y, Color::muli_f(image.get_raw(x, y), if r_value { 0.7 } else { 1.0 }));
            }
        }
    }

    for (i, wreck) in wrecks.iter().enumerate() {
        save(wreck, &format!("../rubble/{}-wreck{}", type_.name, i));
    }

    let maxd = std::cmp::min(std::cmp::max(image.width, image.height), MAX_UI_ICON);
    let mut fit = Pixmap::new(maxd, maxd);
    draw_scaled_fit(&mut fit, &image);

    save(&fit, &format!("../ui/unit-{}-ui", type_.name));
}

/// Generates a scorch pixmap based on parameters. Thread safe. `ScorchGenerator`
pub struct ScorchGenerator {
    pub size: i32,
    pub seed: i32,
    pub color: i32,
    pub scale: f64,
    pub pow: f64,
    pub octaves: f64,
    pub pers: f64,
    pub add: f64,
    pub nscl: f64,
}

impl Default for ScorchGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl ScorchGenerator {
    pub fn new() -> ScorchGenerator {
        ScorchGenerator { size: 80, seed: 0, color: Color::white.rgba(), scale: 18.0, pow: 2.0, octaves: 4.0, pers: 0.4, add: 2.0, nscl: 4.5f32 as f64 }
    }

    pub fn generate(&self) -> Pixmap {
        let mut pix = Pixmap::new(self.size, self.size);

        for x in 0..pix.width {
            for y in 0..pix.height {
                let dst = Mathf::dst(x as f32, y as f32, (self.size / 2) as f32, (self.size / 2) as f32) as f64 / (self.size as f32 / 2.0) as f64;
                let mut scaled = ((dst - 0.5f32 as f64).abs() * 5.0f32 as f64) + self.add;
                scaled -= self.noise(Angles::angle(x as f32, y as f32, (self.size / 2) as f32, (self.size / 2) as f32)) * self.nscl;
                if scaled < 1.5f32 as f64 {
                    pix.set_raw(x, y, self.color);
                }
            }
        }

        pix
    }

    fn noise(&self, angle: f32) -> f64 {
        (Simplex::noise2d(self.seed, self.octaves, self.pers, 1.0 / self.scale, (Angles::trnsx(angle, self.size as f32 / 2.0) + self.size as f32 / 2.0) as f64, (Angles::trnsy(angle, self.size as f32 / 2.0) + self.size as f32 / 2.0) as f64) as f64).powf(self.pow)
    }
}

