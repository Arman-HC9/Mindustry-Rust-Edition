// port of: Mindustry-160.8/core/src/mindustry/graphics/Drawf.java

use crate::graphics::layer::Layer;
use crate::graphics::pal::Pal;
use crate::graphics::shaders::Shaders;
use crate::vars::Vars;
use arc_core::core::Core;
use arc_core::graphics::blending::Blending;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::pixmaps::Pixmaps;
use arc_core::math::angles::Angles;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::position::Position;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::float_seq::FloatSeq;
use arc_core::util::time::Time;
use arc_core::util::tmp::Tmp;

pub struct Drawf;

impl Drawf {
    arc_core::thread_temp!(fn vecs() -> [Vec2; 4] = [Vec2::new(0.0, 0.0); 4]);
    arc_core::thread_temp!(fn points() -> FloatSeq = FloatSeq::new());

    /// Bleeds a mod pixmap if linear filtering is enabled.
    /// `checkBleed(Pixmap pixmap)`
    pub fn check_bleed(pixmap: &mut Pixmap) {
        if Core::settings().get_bool_or("linear", true) {
            Pixmaps::bleed(pixmap);
        }
    }

    /// `flame(float x, float y, int divisions, float rotation, float length, float width, float pan)`
    pub fn flame(x: f32, y: f32, divisions: i32, rotation: f32, length: f32, width: f32, pan: f32) {
        let len1 = length * pan;
        let len2 = length * (1.0 - pan);
        Drawf::points().clear();
        for i in 0..divisions {
            let rot = 90.0 + 180.0 * (i as f32) / (divisions as f32);
            Tmp::v1().trns_exact(rot, width);
            Drawf::point(
                (Tmp::v1().x + width) / width * len1,
                Tmp::v1().y,
                x,
                y,
                rotation,
            );
        }
        for i in 0..divisions {
            let rot = -90.0 + 180.0 * (i as f32) / (divisions as f32);
            Tmp::v1().trns_exact(rot, width);
            Drawf::point(
                len1 + (Tmp::v1().x) / width * len2,
                Tmp::v1().y,
                x,
                y,
                rotation,
            );
        }
        Fill::poly_seq(Drawf::points());
    }

    /// `flameFront(float x, float y, int divisions, float rotation, float length, float width)`
    pub fn flame_front(x: f32, y: f32, mut divisions: i32, rotation: f32, length: f32, width: f32) {
        divisions = Mathf::round_int_step(divisions, 2) + 1;
        Drawf::points().clear();
        for i in 0..=divisions {
            let rot = -90.0 + 180.0 * (i as f32) / (divisions as f32);
            Tmp::v1().trns_exact(rot, width);
            Drawf::point((Tmp::v1().x) / width * length, Tmp::v1().y, x, y, rotation);
        }
        Fill::poly_seq(Drawf::points());
    }

    /// `point(float x, float y, float baseX, float baseY, float rotation)`
    fn point(x: f32, y: f32, base_x: f32, base_y: f32, rotation: f32) {
        Tmp::v1()
            .set_xy(x, y)
            .rotate_rad_exact(rotation * arc_core::math::mathf::degRad);
        Drawf::points().add2(Tmp::v1().x + base_x, Tmp::v1().y + base_y);
    }

    /// `additive(TextureRegion region, Color color, float x, float y)`
    pub fn additive(region: &TextureRegion, color: Color, x: f32, y: f32) {
        Drawf::additive_rotation_layer(region, color, x, y, 0.0, Layer::blockAdditive);
    }

    /// `additive(TextureRegion region, Color color, float x, float y, float rotation)`
    pub fn additive_rotation(region: &TextureRegion, color: Color, x: f32, y: f32, rotation: f32) {
        Drawf::additive_rotation_layer(region, color, x, y, rotation, Layer::blockAdditive);
    }

    /// `additive(TextureRegion region, Color color, float x, float y, float rotation, float layer)`
    pub fn additive_rotation_layer(
        region: &TextureRegion,
        color: Color,
        x: f32,
        y: f32,
        rotation: f32,
        layer: f32,
    ) {
        Drawf::additive_alpha_rotation_layer(region, color, 1.0, x, y, rotation, layer);
    }

    /// `additive(TextureRegion region, Color color, float alpha, float x, float y, float width, float height, float layer)`
    pub fn additive_alpha_width_height_layer(
        region: &TextureRegion,
        color: Color,
        alpha: f32,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        layer: f32,
    ) {
        let pz = Draw::get_z();
        Draw::z(layer);
        Draw::color_ca(&color, alpha * color.a);
        Draw::blend(Blending::additive);
        Draw::rect_rot_wh(region, x, y, width, height, 0.0);
        Draw::blend_reset();
        Draw::color();
        Draw::z(pz);
    }

    /// `additive(TextureRegion region, Color color, float alpha, float x, float y, float rotation, float layer)`
    pub fn additive_alpha_rotation_layer(
        region: &TextureRegion,
        color: Color,
        alpha: f32,
        x: f32,
        y: f32,
        rotation: f32,
        layer: f32,
    ) {
        let pz = Draw::get_z();
        Draw::z(layer);
        Draw::color_ca(&color, alpha * color.a);
        Draw::blend(Blending::additive);
        Draw::rect_rot(region, x, y, rotation);
        Draw::blend_reset();
        Draw::color();
        Draw::z(pz);
    }

    /// `additive(TextureRegion region, Color color, float alpha, float x, float y, float rotation, float layer, float originX, float originY)`
    pub fn additive_alpha_rotation_layer_origin_x_origin_y(
        region: &TextureRegion,
        color: Color,
        alpha: f32,
        x: f32,
        y: f32,
        rotation: f32,
        layer: f32,
        origin_x: f32,
        origin_y: f32,
    ) {
        let pz = Draw::get_z();
        let w = (region.width as f32) * region.scl() * Draw::xscl();
        let h = (region.height as f32) * region.scl() * Draw::yscl();
        Draw::z(layer);
        Draw::color_ca(&color, alpha * color.a);
        Draw::blend(Blending::additive);
        Draw::rect_origin(
            region,
            x,
            y,
            w,
            h,
            w / 2.0 + origin_x * region.scl() * Draw::xscl(),
            h / 2.0 + origin_y * region.scl() * Draw::yscl(),
            rotation,
        );
        Draw::blend_reset();
        Draw::color();
        Draw::z(pz);
    }

    /// `limitLine(Position start, Position dest, float len1, float len2, Color color)`
    pub fn limit_line_color(
        start: &dyn Position,
        dest: &dyn Position,
        len1: f32,
        len2: f32,
        color: Color,
    ) {
        if start.within_pos(dest, len1 + len2) {
            return;
        }
        Tmp::v1().set_pos(dest).sub_pos(start).set_length(len1);
        Tmp::v2().set(Tmp::v1()).scl(-1.0).set_length(len2);
        Drawf::line(
            color,
            start.get_x() + Tmp::v1().x,
            start.get_y() + Tmp::v1().y,
            dest.get_x() + Tmp::v2().x,
            dest.get_y() + Tmp::v2().y,
        );
    }

    /// `limitLine(Position start, Position dest, float len1, float len2)`
    pub fn limit_line(start: &dyn Position, dest: &dyn Position, len1: f32, len2: f32) {
        Drawf::limit_line_color(start, dest, len1, len2, Pal::accent);
    }

    /// `dashLineDst(Color color, float x, float y, float x2, float y2)`
    pub fn dash_line_dst(color: Color, x: f32, y: f32, x2: f32, y2: f32) {
        Drawf::dash_line_segments(
            color,
            x,
            y,
            x2,
            y2,
            (Mathf::dst(x, y, x2, y2) / (Vars::tilesize as f32) * 1.6) as i32,
        );
    }

    /// `dashLine(Color color, float x, float y, float x2, float y2)`
    pub fn dash_line(color: Color, x: f32, y: f32, x2: f32, y2: f32) {
        Drawf::dash_line_segments(
            color,
            x,
            y,
            x2,
            y2,
            (arc_core::math::mathf::java_fmax((x - x2).abs(), (y - y2).abs())
                / (Vars::tilesize as f32)
                * 2.0) as i32,
        );
    }

    /// `dashLine(Color color, float x, float y, float x2, float y2, int segments)`
    pub fn dash_line_segments(color: Color, x: f32, y: f32, x2: f32, y2: f32, segments: i32) {
        Lines::stroke(3.0);
        Draw::color_ca(&Pal::gray, color.a);
        Lines::dash_line(x, y, x2, y2, segments);
        Lines::stroke_color(1.0, &color);
        Lines::dash_line(x, y, x2, y2, segments);
        Draw::reset();
    }

    /// `line(Color color, float x, float y, float x2, float y2)`
    pub fn line(color: Color, x: f32, y: f32, x2: f32, y2: f32) {
        Lines::stroke(3.0);
        Draw::color_ca(&Pal::gray, color.a);
        Lines::line(x, y, x2, y2);
        Lines::stroke_color(1.0, &color);
        Lines::line(x, y, x2, y2);
        Draw::reset();
    }

    /// `dashLineBasic(float x, float y, float x2, float y2)`
    pub fn dash_line_basic(x: f32, y: f32, x2: f32, y2: f32) {
        Lines::dash_line(
            x,
            y,
            x2,
            y2,
            (arc_core::math::mathf::java_fmax((x - x2).abs(), (y - y2).abs())
                / (Vars::tilesize as f32)
                * 2.0) as i32,
        );
    }

    /// `dashSquare(Color color, float x, float y, float size)`
    pub fn dash_square(color: Color, x: f32, y: f32, size: f32) {
        Drawf::dash_rect_x_y_width_height(color, x - size / 2.0, y - size / 2.0, size, size);
    }

    /// `dashRect(Color color, Rect rect)`
    pub fn dash_rect(color: Color, rect: Rect) {
        Drawf::dash_rect_x_y_width_height(color, rect.x, rect.y, rect.width, rect.height);
    }

    /// `dashRect(Color color, float x, float y, float width, float height)`
    pub fn dash_rect_x_y_width_height(color: Color, x: f32, y: f32, width: f32, height: f32) {
        Drawf::dash_line(color, x, y, x + width, y);
        Drawf::dash_line(color, x + width, y, x + width, y + height);
        Drawf::dash_line(color, x + width, y + height, x, y + height);
        Drawf::dash_line(color, x, y + height, x, y);
    }

    /// `dashSquareBasic(float x, float y, float size)`
    pub fn dash_square_basic(x: f32, y: f32, size: f32) {
        Drawf::dash_rect_basic(x - size / 2.0, y - size / 2.0, size, size);
    }

    /// `dashRectBasic(float x, float y, float width, float height)`
    pub fn dash_rect_basic(x: f32, y: f32, width: f32, height: f32) {
        Drawf::dash_line_basic(x, y, x + width, y);
        Drawf::dash_line_basic(x + width, y, x + width, y + height);
        Drawf::dash_line_basic(x + width, y + height, x, y + height);
        Drawf::dash_line_basic(x, y + height, x, y);
    }

    /// `target(float x, float y, float rad, Color color)`
    pub fn target(x: f32, y: f32, rad: f32, color: Color) {
        Drawf::target_alpha(x, y, rad, 1.0, color);
    }

    /// `target(float x, float y, float rad, float alpha, Color color)`
    pub fn target_alpha(x: f32, y: f32, rad: f32, alpha: f32, color: Color) {
        Lines::stroke(3.0);
        Draw::color_ca(&Pal::gray, alpha);
        Lines::poly_rot(x, y, 4, rad, Time::get().time * 1.5);
        Lines::spikes_rot(
            x,
            y,
            3.0 / 7.0 * rad,
            6.0 / 7.0 * rad,
            4,
            Time::get().time * 1.5,
        );
        Lines::stroke(1.0);
        Draw::color_ca(&color, alpha);
        Lines::poly_rot(x, y, 4, rad, Time::get().time * 1.5);
        Lines::spikes_rot(
            x,
            y,
            3.0 / 7.0 * rad,
            6.0 / 7.0 * rad,
            4,
            Time::get().time * 1.5,
        );
        Draw::reset();
    }

    /// `shadow(float x, float y, float rad)`
    pub fn shadow(x: f32, y: f32, rad: f32) {
        Drawf::shadow_alpha(x, y, rad, 1.0);
    }

    /// `squareShadow(float x, float y, float rad, float alpha)`
    pub fn square_shadow(x: f32, y: f32, rad: f32, alpha: f32) {
        Draw::color_rgba(0.0, 0.0, 0.0, 0.4 * alpha);
        Draw::rect_name_wh(
            "square-shadow",
            x,
            y,
            rad * Draw::xscl(),
            rad * Draw::yscl(),
        );
        Draw::color();
    }

    /// `shadow(float x, float y, float rad, float alpha)`
    pub fn shadow_alpha(x: f32, y: f32, rad: f32, alpha: f32) {
        Draw::color_rgba(0.0, 0.0, 0.0, 0.4 * alpha);
        Draw::rect_name_wh(
            "circle-shadow",
            x,
            y,
            rad * Draw::xscl(),
            rad * Draw::yscl(),
        );
        Draw::color();
    }

    /// `shadow(TextureRegion region, float x, float y, float rotation)`
    pub fn shadow_region_rotation(region: &TextureRegion, x: f32, y: f32, rotation: f32) {
        Draw::color_c(&Pal::shadow);
        Draw::rect_rot(region, x, y, rotation);
        Draw::color();
    }

    /// `shadow(TextureRegion region, float x, float y)`
    pub fn shadow_region(region: &TextureRegion, x: f32, y: f32) {
        Draw::color_c(&Pal::shadow);
        Draw::rect_region(region, x, y);
        Draw::color();
    }

    /// `shadow(TextureRegion region, float x, float y, float width, float height, float rotation)`
    pub fn shadow_region_width_height_rotation(
        region: &TextureRegion,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        rotation: f32,
    ) {
        Draw::color_c(&Pal::shadow);
        Draw::rect_rot_wh(region, x, y, width, height, rotation);
        Draw::color();
    }

    /// `liquid(TextureRegion region, float x, float y, float alpha, Color color, float rotation)`
    pub fn liquid_rotation(
        region: &TextureRegion,
        x: f32,
        y: f32,
        alpha: f32,
        color: Color,
        rotation: f32,
    ) {
        if alpha < 1.0 / 255.0 {
            return;
        }
        Draw::color_ca(&color, alpha * color.a);
        Draw::rect_rot(region, x, y, rotation);
        Draw::color();
    }

    /// `liquid(TextureRegion region, float x, float y, float alpha, Color color)`
    pub fn liquid(region: &TextureRegion, x: f32, y: f32, alpha: f32, color: Color) {
        if alpha < 1.0 / 255.0 {
            return;
        }
        Draw::color_ca(&color, alpha * color.a);
        Draw::rect_region(region, x, y);
        Draw::color();
    }

    /// `dashCircle(float x, float y, float rad, Color color)`
    pub fn dash_circle(x: f32, y: f32, rad: f32, color: Color) {
        Lines::stroke_color(3.0, &Pal::gray);
        Lines::dash_circle(x, y, rad);
        Lines::stroke_color(1.0, &color);
        Lines::dash_circle(x, y, rad);
        Draw::reset();
    }

    /// `circles(float x, float y, float rad)`
    pub fn circles(x: f32, y: f32, rad: f32) {
        Drawf::circles_color(x, y, rad, Pal::accent);
    }

    /// `circles(float x, float y, float rad, Color color)`
    pub fn circles_color(x: f32, y: f32, rad: f32, color: Color) {
        Lines::stroke_color(3.0, &Pal::gray);
        Lines::circle(x, y, rad);
        Lines::stroke_color(1.0, &color);
        Lines::circle(x, y, rad);
        Draw::reset();
    }

    /// `select(float x, float y, float radius, Color color)`
    pub fn select(x: f32, y: f32, radius: f32, color: Color) {
        Lines::stroke_color(3.0, &Pal::gray);
        Lines::square(x, y, radius + 1.0);
        Lines::stroke_color(1.0, &color);
        Lines::square(x, y, radius);
        Draw::reset();
    }

    /// `square(float x, float y, float radius, float rotation, Color color)`
    pub fn square_rotation_color(x: f32, y: f32, radius: f32, rotation: f32, color: Color) {
        Drawf::square_rotation_color_bg_color(
            x,
            y,
            radius,
            rotation,
            color,
            *Pal::gray.write(Tmp::c3()).set_a(color.a),
        );
    }

    /// `square(float x, float y, float radius, float rotation, Color color, Color bgColor)`
    pub fn square_rotation_color_bg_color(
        x: f32,
        y: f32,
        radius: f32,
        rotation: f32,
        color: Color,
        bg_color: Color,
    ) {
        Drawf::square_rotation_color_bg_color_scaling(x, y, radius, rotation, color, bg_color, 1.0);
    }

    /// `square(float x, float y, float radius, float rotation, Color color, Color bgColor, float scaling)`
    pub fn square_rotation_color_bg_color_scaling(
        x: f32,
        y: f32,
        radius: f32,
        rotation: f32,
        color: Color,
        bg_color: Color,
        scaling: f32,
    ) {
        Lines::stroke_color(3.0 * scaling, &bg_color);
        Lines::square_rot(x, y, radius + 1.0 * scaling, rotation);
        Lines::stroke_color(1.0 * scaling, &color);
        Lines::square_rot(x, y, radius + 1.0 * scaling, rotation);
        Draw::reset();
    }

    /// `cross(float x, float y, float radius, Color color)`
    pub fn cross(x: f32, y: f32, radius: f32, color: Color) {
        Lines::stroke_color(3.0, Pal::gray.write(Tmp::c3()).set_a(color.a));
        Lines::line_angle_center(x, y, 45.0, radius + 1.0);
        Lines::line_angle_center(x, y, 135.0, radius + 1.0);
        Lines::stroke_color(1.0, &color);
        Lines::line_angle_center(x, y, 45.0, radius + 1.0);
        Lines::line_angle_center(x, y, 135.0, radius + 1.0);
        Draw::reset();
    }

    /// `poly(float x, float y, int sides, float radius, float rotation, Color color)`
    pub fn poly(x: f32, y: f32, sides: i32, radius: f32, rotation: f32, color: Color) {
        Lines::stroke_color(3.0, &Pal::gray);
        Lines::poly_rot(x, y, sides, radius + 1.0, rotation);
        Lines::stroke_color(1.0, &color);
        Lines::poly_rot(x, y, sides, radius + 1.0, rotation);
        Draw::reset();
    }

    /// `fillPoly(float x, float y, int sides, float radius, float rotation, Color color)`
    pub fn fill_poly(x: f32, y: f32, sides: i32, radius: f32, rotation: f32, color: Color) {
        Drawf::fill_poly_bg_color_scl(x, y, sides, radius, rotation, color, Pal::gray, 1.0);
    }

    /// `fillPoly(float x, float y, int sides, float radius, float rotation, Color color, Color bgColor, float scl)`
    pub fn fill_poly_bg_color_scl(
        x: f32,
        y: f32,
        sides: i32,
        radius: f32,
        rotation: f32,
        color: Color,
        bg_color: Color,
        scl: f32,
    ) {
        Draw::color_ca(&bg_color, color.a);
        Fill::poly_rot(x, y, sides, radius + 2.0 * scl, rotation);
        Draw::color_c(&color);
        Fill::poly_rot(x, y, sides, radius, rotation);
        Draw::reset();
    }

    /// `square(float x, float y, float radius, float rotation)`
    pub fn square_rotation(x: f32, y: f32, radius: f32, rotation: f32) {
        Drawf::square_rotation_color(x, y, radius, rotation, Pal::accent);
    }

    /// `square(float x, float y, float radius, Color color)`
    pub fn square_color(x: f32, y: f32, radius: f32, color: Color) {
        Drawf::square_rotation_color(x, y, radius, 45.0, color);
    }

    /// `square(float x, float y, float radius)`
    pub fn square(x: f32, y: f32, radius: f32) {
        Drawf::square_rotation(x, y, radius, 45.0);
    }

    /// `arrow(float x, float y, float x2, float y2, float length, float radius)`
    pub fn arrow(x: f32, y: f32, x2: f32, y2: f32, length: f32, radius: f32) {
        Drawf::arrow_color(x, y, x2, y2, length, radius, Pal::accent);
    }

    /// `arrow(float x, float y, float x2, float y2, float length, float radius, Color color)`
    pub fn arrow_color(x: f32, y: f32, x2: f32, y2: f32, length: f32, radius: f32, color: Color) {
        let angle = Angles::angle(x, y, x2, y2);
        let space = 2.0;
        Tmp::v1().set_xy(x2, y2).sub_xy(x, y).limit(length);
        let vx = Tmp::v1().x + x;
        let vy = Tmp::v1().y + y;
        Draw::color_c(&Pal::gray);
        Fill::poly_rot(vx, vy, 3, radius + space, angle);
        Draw::color_c(&color);
        Fill::poly_rot(vx, vy, 3, radius, angle);
        Draw::color();
    }

    /// `tri(float x, float y, float width, float length, float rotation)`
    pub fn tri(x: f32, y: f32, width: f32, length: f32, rotation: f32) {
        let fx = Angles::trnsx(rotation, length);
        let fy = Angles::trnsy(rotation, length);
        let rx = Angles::trnsx(rotation - 90.0, width / 2.0);
        let ry = Angles::trnsy(rotation - 90.0, width / 2.0);
        Fill::tri(x + rx, y + ry, x + fx, y + fy, x - rx, y - ry);
    }

    /// Draws a sprite that should be light-wise correct, when rotated. Provided sprite must be symmetrical in shape.
    /// `spinSprite(TextureRegion region, float x, float y, float r)`
    pub fn spin_sprite(region: &TextureRegion, x: f32, y: f32, mut r: f32) {
        let a = Draw::get_color_alpha();
        r = Mathf::mod_(r, 90.0);
        Draw::rect_rot(region, x, y, r);
        Draw::alpha(r / 90.0 * a);
        Draw::rect_rot(region, x, y, r - 90.0);
        Draw::alpha(a);
    }
}

impl Drawf {
    /// `Self::underwater(Runnable run)`
    pub fn underwater(run: arc_core::graphics::g2d::batch::Runnable) {
        Vars::renderer().blocks.floor.draw_underwater(run);
    }

    /// `buildBeam(float x, float y, float tx, float ty, float radius)`
    pub fn build_beam(x: f32, y: f32, tx: f32, ty: f32, radius: f32) {
        use arc_core::graphics::g2d::fill::Fill;
        use arc_core::graphics::g2d::lines::Lines;
        use arc_core::math::angles::Angles;
        use arc_core::math::geom::vec2::Vec2;

        let ang = Angles::angle(x, y, tx, ty);

        let mut vecs = [Vec2::new(tx - radius, ty - radius), Vec2::new(tx + radius, ty - radius), Vec2::new(tx - radius, ty + radius), Vec2::new(tx + radius, ty + radius)];

        // Arrays.sort(vecs, Structs.comparingFloat(vec -> -Angles.angleDist(Angles.angle(x, y, vec.x, vec.y), ang)))
        vecs.sort_by(|a, b| {
            let ka = -Angles::angle_dist(Angles::angle(x, y, a.x, a.y), ang);
            let kb = -Angles::angle_dist(Angles::angle(x, y, b.x, b.y), ang);
            ka.total_cmp(&kb)
        });

        // Geometry.findClosest(x, y, vecs)
        let mut close = 0;
        let mut cdist = 0.0f32;
        for (i, v) in vecs.iter().enumerate() {
            let dst = Mathf::dst2(x, y, v.x, v.y);
            if i == 0 || dst < cdist {
                close = i;
                cdist = dst;
            }
        }

        let (x1, y1) = (vecs[0].x, vecs[0].y);
        let (x2, y2) = (vecs[close].x, vecs[close].y);
        let (x3, y3) = (vecs[1].x, vecs[1].y);

        if Vars::renderer().animate_shields.get() {
            if close != 0 && close != 1 {
                Fill::tri(x, y, x1, y1, x2, y2);
                Fill::tri(x, y, x3, y3, x2, y2);
            } else {
                Fill::tri(x, y, x1, y1, x3, y3);
            }
        } else {
            Lines::line(x, y, x1, y1);
            Lines::line(x, y, x3, y3);
        }
    }

    /// `text(String text, float x, float y, Color color)`
    pub fn text_color(text: &str, x: f32, y: f32, color: &Color) {
        Self::text_rot(text, x, y, 0.0, color, 1.0, arc_core::util::align::Align::center);
    }

    /// `text(String text, float x, float y, Color color, float scale)`
    pub fn text_scale(text: &str, x: f32, y: f32, color: &Color, scale: f32) {
        Self::text_rot(text, x, y, 0.0, color, scale, arc_core::util::align::Align::center);
    }

    /// `text(String text, float x, float y, Color color, float scale, int align)`
    pub fn text_align(text: &str, x: f32, y: f32, color: &Color, scale: f32, align: i32) {
        Self::text_rot(text, x, y, 0.0, color, scale, align);
    }

    /// `text(String text, float x, float y, float rotation, Color color, float scale, int align)`
    pub fn text_rot(text: &str, x: f32, y: f32, rotation: f32, color: &Color, scale: f32, align: i32) {
        use arc_core::util::align::Align;
        let font = crate::ui::fonts::Fonts::outline();
        let ints = font.uses_integer_positions();
        font.set_use_integer_positions(false);
        font.get_data().set_scale(0.25 / arc_core::scene::ui::layout::scl::Scl::scl1() * scale);
        font.set_color(color);
        font.get_cache().clear();
        let layout = font.get_cache().add_text_wrap(text, x, y, 0.0, align, false);
        if rotation != 0.0 {
            let vertical_fraction = if (align & Align::bottom) != 0 { 1.0 } else if (align & Align::top) != 0 { 0.0 } else { 0.5 };
            font.get_cache().set_rotation(rotation, x, y - layout.height * vertical_fraction);
        }
        if color.a < 1.0 {
            font.get_cache().set_alphas(color.a);
        }
        font.get_cache().draw();
        font.get_data().set_scale(1.0);
        font.set_color(&Color::white);
        font.set_use_integer_positions(ints);
    }

    /// Sets Draw.z to the text layer, and returns the previous layer.
    /// `text()`
    pub fn text() -> f32 {
        let z = Draw::get_z();
        if Vars::renderer().pixelate.get() {
            Draw::z(crate::graphics::layer::Layer::endPixeled);
        }

        z
    }

    /// `Self::light(float x, float y, float radius, Color color, float opacity)`
    pub fn light(x: f32, y: f32, radius: f32, color: &Color, opacity: f32) {
        let Some(renderer) = Vars::renderer_opt() else {
            return;
        };
        renderer.lights.add_circle(x, y, radius, color, opacity);
    }

    /// `Self::light(Position pos, float radius, Color color, float opacity)`
    pub fn light_pos(pos: &dyn Position, radius: f32, color: &Color, opacity: f32) {
        if Vars::renderer_opt().is_none() {
            return;
        }
        Self::light(pos.get_x(), pos.get_y(), radius, color, opacity);
    }

    /// `Self::light(float x, float y, TextureRegion region, Color color, float opacity)`
    pub fn light_region(x: f32, y: f32, region: &TextureRegion, color: &Color, opacity: f32) {
        Self::light_region_rot(x, y, region, 0.0, color, opacity);
    }

    /// `Self::light(float x, float y, TextureRegion region, float rotation, Color color, float opacity)`
    pub fn light_region_rot(
        x: f32,
        y: f32,
        region: &TextureRegion,
        rotation: f32,
        color: &Color,
        opacity: f32,
    ) {
        let Some(renderer) = Vars::renderer_opt() else {
            return;
        };
        renderer
            .lights
            .add_region_rot(x, y, region, rotation, color, opacity);
    }

    /// `Self::light(float x, float y, float x2, float y2)`
    pub fn light_line(x: f32, y: f32, x2: f32, y2: f32) {
        let Some(renderer) = Vars::renderer_opt() else {
            return;
        };
        renderer
            .lights
            .line(x, y, x2, y2, 30.0, &Color::orange, 0.3);
    }

    /// `Self::light(float x, float y, float x2, float y2, float stroke, Color tint, float alpha)`
    pub fn light_line_stroke(
        x: f32,
        y: f32,
        x2: f32,
        y2: f32,
        stroke: f32,
        tint: &Color,
        alpha: f32,
    ) {
        let Some(renderer) = Vars::renderer_opt() else {
            return;
        };
        renderer.lights.line(x, y, x2, y2, stroke, tint, alpha);
    }

    /// `Self::selected(Tile tile, Color color)`
    pub fn selected_tile(tile: &crate::world::tile::Tile, color: Color) {
        Self::selected(tile.xi(), tile.yi(), tile.block(), color);
    }

    /// `Self::selected(int x, int y, Block block, Color color)`
    pub fn selected(x: i32, y: i32, block: &crate::world::block::Block, color: Color) {
        Draw::color_c(&color);
        let tilesize = Vars::tilesize as f32;
        for i in 0..4 {
            let p = Geometry::d8edge(i);
            let offset = -((block.size.get() - 1).max(0) as f32) / 2.0 * tilesize;
            Draw::rect_name_rot(
                "block-select",
                x as f32 * tilesize + block.offset.get() + offset * p.x as f32,
                y as f32 * tilesize + block.offset.get() + offset * p.y as f32,
                (i * 90) as f32,
            );
        }
        Draw::reset();
    }

    /// `laser(TextureRegion line, TextureRegion edge, float x, float y, float x2, float y2)`
    pub fn laser_edge(
        line: &TextureRegion,
        edge: &TextureRegion,
        x: f32,
        y: f32,
        x2: f32,
        y2: f32,
    ) {
        Self::laser_scale(line, edge, edge, x, y, x2, y2, 1.0);
    }

    /// `laser(TextureRegion line, TextureRegion start, TextureRegion end, float x, float y, float x2, float y2)`
    pub fn laser_ends(
        line: &TextureRegion,
        start: &TextureRegion,
        end: &TextureRegion,
        x: f32,
        y: f32,
        x2: f32,
        y2: f32,
    ) {
        Self::laser_scale(line, start, end, x, y, x2, y2, 1.0);
    }

    /// `laser(TextureRegion line, TextureRegion edge, float x, float y, float x2, float y2, float scale)`
    pub fn laser_edge_scale(
        line: &TextureRegion,
        edge: &TextureRegion,
        x: f32,
        y: f32,
        x2: f32,
        y2: f32,
        scale: f32,
    ) {
        Self::laser_scale(line, edge, edge, x, y, x2, y2, scale);
    }

    /// `laser(TextureRegion line, TextureRegion start, TextureRegion end, float x, float y, float x2, float y2, float scale)`
    #[allow(clippy::too_many_arguments)]
    pub fn laser_scale(
        line: &TextureRegion,
        start: &TextureRegion,
        end: &TextureRegion,
        x: f32,
        y: f32,
        x2: f32,
        y2: f32,
        scale: f32,
    ) {
        Self::laser_light(line, start, end, x, y, x2, y2, scale, true);
    }

    /// `laser(TextureRegion line, TextureRegion start, TextureRegion end, float x, float y, float x2, float y2, float scale, boolean light)`
    #[allow(clippy::too_many_arguments)]
    pub fn laser_light(
        line: &TextureRegion,
        start: &TextureRegion,
        end: &TextureRegion,
        x: f32,
        y: f32,
        x2: f32,
        y2: f32,
        scale: f32,
        light: bool,
    ) {
        Self::laser_lod(line, start, end, x, y, x2, y2, scale, light, true);
    }

    /// `laser(TextureRegion line, TextureRegion start, TextureRegion end, float x, float y, float x2, float y2, float scale, boolean light, boolean useLod)`
    #[allow(clippy::too_many_arguments)]
    pub fn laser_lod(
        line: &TextureRegion,
        start: &TextureRegion,
        end: &TextureRegion,
        x: f32,
        y: f32,
        x2: f32,
        y2: f32,
        scale: f32,
        light: bool,
        use_lod: bool,
    ) {
        let scl = 8.0 * scale * Draw::scl();
        let rot = Mathf::angle(x2 - x, y2 - y);
        let vx = Mathf::cos_deg(rot) * scl;
        let vy = Mathf::sin_deg(rot) * scl;
        let lod = if use_lod {
            if start.width as f32 * scale * start.scl() < 10.0 {
                crate::graphics::lod::STATE.get().alpha1
            } else {
                crate::graphics::lod::STATE.get().alpha2
            }
        } else {
            1.0
        };
        let a = Draw::get_color_alpha();

        if a >= 1.0 / 255.0 {
            if lod > 0.0001 {
                Draw::alpha(lod * a);
                Draw::rect_rot_wh(
                    start,
                    x,
                    y,
                    start.width as f32 * scale * start.scl(),
                    start.height as f32 * scale * start.scl(),
                    rot + 180.0,
                );
                Draw::rect_rot_wh(
                    end,
                    x2,
                    y2,
                    end.width as f32 * scale * end.scl(),
                    end.height as f32 * scale * end.scl(),
                    rot,
                );
                Draw::alpha(a);
            }

            Lines::stroke(12.0 * scale);
            Lines::line_region(line, x + vx, y + vy, x2 - vx, y2 - vy, false);
            Lines::stroke(1.0);
        }

        if light {
            Self::light_line(x, y, x2, y2);
        }
    }

    /// `construct(float x, float y, TextureRegion region, float rotation, float progress, float alpha, float time)`
    pub fn construct_region(
        x: f32,
        y: f32,
        region: &TextureRegion,
        rotation: f32,
        progress: f32,
        alpha: f32,
        time: f32,
    ) {
        Self::construct_color(x, y, region, Pal::accent, rotation, progress, alpha, time);
    }

    /// `construct(float x, float y, TextureRegion region, Color color, float rotation, float progress, float alpha, float time)`
    #[allow(clippy::too_many_arguments)]
    pub fn construct_color(
        x: f32,
        y: f32,
        region: &TextureRegion,
        color: Color,
        rotation: f32,
        progress: f32,
        alpha: f32,
        time: f32,
    ) {
        let build = Shaders::build();
        *build.region.borrow_mut() = region.clone();
        build.progress.set(progress);
        let mut c = color;
        c.a = alpha;
        build.color.set(c);
        build.time.set(-time / 20.0);

        Draw::shader(build.clone());
        Draw::rect_rot(region, x, y, rotation);
        Draw::shader_reset();

        Draw::reset();
    }

    /// `construct(Building t, TextureRegion region, float rotation, float progress, float alpha, float time)`
    pub fn construct_building(
        t: &dyn crate::gen_::Buildingc,
        region: &TextureRegion,
        rotation: f32,
        progress: f32,
        alpha: f32,
        time: f32,
    ) {
        Self::construct_building_color(t, region, Pal::accent, rotation, progress, alpha, time);
    }

    /// `construct(Building t, TextureRegion region, Color color, float rotation, float progress, float alpha, float time)`
    pub fn construct_building_color(
        t: &dyn crate::gen_::Buildingc,
        region: &TextureRegion,
        color: Color,
        rotation: f32,
        progress: f32,
        alpha: f32,
        time: f32,
    ) {
        Self::construct_building_size(
            t,
            region,
            color,
            rotation,
            progress,
            alpha,
            time,
            t.block().size.get() as f32 * Vars::tilesize as f32 - 4.0,
        );
    }

    /// `construct(Building t, TextureRegion region, Color color, float rotation, float progress, float alpha, float time, float size)`
    #[allow(clippy::too_many_arguments)]
    pub fn construct_building_size(
        t: &dyn crate::gen_::Buildingc,
        region: &TextureRegion,
        color: Color,
        rotation: f32,
        progress: f32,
        alpha: f32,
        time: f32,
        size: f32,
    ) {
        let build = Shaders::build();
        *build.region.borrow_mut() = region.clone();
        build.progress.set(progress);
        let mut c = color;
        c.a = alpha;
        build.color.set(c);
        build.time.set(-time / 20.0);

        Draw::shader(build.clone());
        Draw::rect_rot(region, t.x(), t.y(), rotation);
        Draw::shader_reset();

        Draw::color_c(&Pal::accent);
        Draw::alpha(alpha);

        Lines::line_angle_center(
            t.x() + Mathf::sin_scl(time, 20.0, size / 2.0),
            t.y(),
            90.0,
            size,
        );

        Draw::reset();
    }

    /// `construct(Building t, UnlockableContent content, float rotation, float progress, float alpha, float time)`
    pub fn construct_content(
        t: &dyn crate::gen_::Buildingc,
        content: &crate::ctype::unlockable_content::UnlockableContent,
        rotation: f32,
        progress: f32,
        alpha: f32,
        time: f32,
    ) {
        let icon = content
            .full_icon
            .borrow()
            .clone()
            .expect("NullPointerException: fullIcon");
        Self::construct_building(t, &icon, rotation, progress, alpha, time);
    }
}
