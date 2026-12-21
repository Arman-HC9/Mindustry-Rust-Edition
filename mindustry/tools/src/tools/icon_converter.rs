// port of: Mindustry-160.8/tools/src/mindustry/tools/IconConverter.java

//! `IconConverter`: converts the icon PNGs into SVG shapes (marching squares) to merge them into the icon font with Inkscape/Fontello.

use arc_core::files::fi::Fi;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::rt::java::float_to_string;
use arc_core::util::log::Log;
use arc_core::util::os::OS;
use arc_core::util::time::Time;

pub struct IconConverter {
    out: String,
    width: f32,
    height: f32,
}

impl IconConverter {
    /// `main(String[] __)`
    pub fn main() {
        // Process for adding an icon to the font: see the Java source (png -> svg with this tool, then Fontello and FontForge).
        Log::info("Converting icons...", &[]);
        Time::mark();
        Fi::get("fontgen/icons").delete_directory();
        Fi::get("fontgen/icon_parts").delete_directory();

        let mut files: Vec<Fi> = Vec::new();

        for img in Fi::new("icons").list() {
            if img.extension() == "png" {
                let dst = Fi::new("fontgen/icons").child(&format!("{}.svg", img.name_without_extension().replace("icon-", "")));
                IconConverter { out: String::new(), width: 0.0, height: 0.0 }.convert(&Pixmap::new_file(&img), &dst);
                dst.copy_to(&Fi::new("fontgen/icon_parts/").child(&dst.name()));
                files.push(dst);
            }
        }

        let mut args: Vec<String> = ["inkscape", "--batch-process", "--actions", "select-all; path-union; fit-canvas-to-selection; export-overwrite; export-do"].iter().map(|s| s.to_string()).collect();
        args.extend(files.iter().map(|f| f.absolute_path()));

        for f in Fi::get("fontgen/extra").find_all().iter() {
            f.copy_to(&Fi::get("fontgen/icons").child(&f.name()));
        }

        Log::info("Merging paths...", &[]);
        let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        Log::info("@", &[&OS::exec(&refs)]);

        Log::info("Done converting icons in &lm@&lgs.", &[&(Time::elapsed() / 1000.0)]);
        std::process::exit(0);
    }

    fn convert(&mut self, pixmap: &Pixmap, output: &Fi) {
        let (w, h) = (pixmap.width, pixmap.height);
        let mut grid = vec![vec![false; h as usize]; w as usize];

        for x in 0..w {
            for y in 0..h {
                grid[x as usize][(h - 1 - y) as usize] = !pixmap.empty(x, y);
            }
        }

        let (xscl, yscl) = (1.0f32, 1.0f32);
        let scl = xscl;

        self.width = w as f32;
        self.height = h as f32;

        self.out.push_str(&format!("<svg width=\"{}\" height=\"{}\">\n", w, h));

        for x in -1..w {
            for y in -1..h {
                let index = Self::index(x, y, &grid);

                let (leftx, boty, rightx, topy) = (x as f32 * xscl, y as f32 * yscl, x as f32 * xscl + xscl, y as f32 * xscl + yscl);
                let (midx, midy) = (x as f32 * xscl + xscl / 2.0, y as f32 * yscl + yscl / 2.0);
                let _ = (rightx, topy);

                match index {
                    0 => {
                    }
                    1 => {
                        self.tri( leftx, midy, leftx, topy, midx, topy );
                    }
                    2 => {
                        self.tri( midx, topy, rightx, topy, rightx, midy );
                    }
                    3 => {
                        self.rect(leftx, midy, scl, scl / 2.0);
                    }
                    4 => {
                        self.tri( midx, boty, rightx, boty, rightx, midy );
                    }
                    5 => {
                        self.tri( leftx, midy, midx, midy, midx, boty );
                        self.tri( midx, topy, midx, midy, rightx, midy );
                        self.rect(leftx, midy, scl / 2.0, scl / 2.0);
                        self.rect(midx, boty, scl / 2.0, scl / 2.0);
                    }
                    6 => {
                        self.rect(midx, boty, scl / 2.0, scl);
                    }
                    7 => {
                        self.tri( leftx, midy, midx, midy, midx, boty );
                        self.rect(leftx, midy, scl, scl / 2.0);
                        self.rect(midx, boty, scl / 2.0, scl / 2.0);
                    }
                    8 => {
                        self.tri( leftx, boty, leftx, midy, midx, boty );
                    }
                    9 => {
                        self.rect(leftx, boty, scl / 2.0, scl);
                    }
                    10 => {
                        self.tri( midx, boty, midx, midy, rightx, midy );
                        self.tri( leftx, midy, midx, midy, midx, topy );
                        self.rect(midx, midy, scl / 2.0, scl / 2.0);
                        self.rect(leftx, boty, scl / 2.0, scl / 2.0);
                    }
                    11 => {
                        self.tri( midx, boty, midx, midy, rightx, midy );
                        self.rect(leftx, midy, scl, scl / 2.0);
                        self.rect(leftx, boty, scl / 2.0, scl / 2.0);
                    }
                    12 => {
                        self.rect(leftx, boty, scl, scl / 2.0);
                    }
                    13 => {
                        self.tri( midx, topy, midx, midy, rightx, midy );
                        self.rect(leftx, boty, scl, scl / 2.0);
                        self.rect(leftx, midy, scl / 2.0, scl / 2.0);
                    }
                    14 => {
                        self.tri( leftx, midy, midx, midy, midx, topy );
                        self.rect(leftx, boty, scl, scl / 2.0);
                        self.rect(midx, midy, scl / 2.0, scl / 2.0);
                    }
                    15 => {
                        self.square(midx, midy, scl);
                    }
                    _ => {}
                }
            }
        }

        self.out.push_str("</svg>");

        output.write_string(&self.out);
    }

    fn square(&mut self, x: f32, y: f32, size: f32) {
        self.rect(x - size / 2.0, y - size / 2.0, size, size);
    }

    fn tri(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32) {
        self.out.push_str("<polygon points=\"");
        self.out.push_str(&format!("{},{} ", float_to_string(x1 + 0.5), float_to_string(self.flip(y1 + 0.5))));
        self.out.push_str(&format!("{},{} ", float_to_string(x2 + 0.5), float_to_string(self.flip(y2 + 0.5))));
        self.out.push_str(&format!("{},{}\" ", float_to_string(x3 + 0.5), float_to_string(self.flip(y3 + 0.5))));
        self.out.push_str("style=\"fill:white\" />\n");
    }

    fn rect(&mut self, x1: f32, y1: f32, width: f32, height: f32) {
        self.out.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" style=\"fill:white\" />\n",
            float_to_string(x1 + 0.5),
            float_to_string(self.flip(y1 + 0.5) - height),
            float_to_string(width),
            float_to_string(height)
        ));
    }

    fn flip(&self, y: f32) -> f32 {
        self.height - y
    }

    fn index(x: i32, y: i32, grid: &[Vec<bool>]) -> i32 {
        let botleft = Self::sample(grid, x, y);
        let botright = Self::sample(grid, x + 1, y);
        let topright = Self::sample(grid, x + 1, y + 1);
        let topleft = Self::sample(grid, x, y + 1);
        (botleft << 3) | (botright << 2) | (topright << 1) | topleft
    }

    fn sample(grid: &[Vec<bool>], x: i32, y: i32) -> i32 {
        if x < 0 || y < 0 || x as usize >= grid.len() || y as usize >= grid[0].len() { 0 } else if grid[x as usize][y as usize] { 1 } else { 0 }
    }
}
