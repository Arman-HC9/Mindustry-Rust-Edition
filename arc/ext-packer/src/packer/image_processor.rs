// port of: Arc-160.8/extensions/packer/src/arc/packer/ImageProcessor.java

//! Port notes: `crcs` is a `java.util.HashMap` that is only looked up, never iterated, so a std `HashMap` keeps the
//! behavior. The stored `Rect` shares its alias set with the one in `rects` (see `Rect`).

use std::collections::HashMap;
use std::rc::Rc;

use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::rt::java::math_round_f;
use arc_core::rt::jfile::JFile;
use sha1::{Digest, Sha1};

use crate::packer::texture_packer::{Alias, Rect, Settings};

pub struct ImageProcessor {
    settings: Settings,
    crcs: HashMap<String, Rect>,
    rects: Vec<Rect>,
    scale: f32,
    resampling: bool,
}

impl ImageProcessor {
    pub fn new(settings: Settings) -> Self {
        ImageProcessor { settings, crcs: HashMap::new(), rects: Vec::new(), scale: 1.0, resampling: false }
    }

    /// `addImage(File file, String rootPath)`
    /// @param rootPath Used to strip the root directory prefix from image file names, can be null.
    pub fn add_image_file(&mut self, file: &JFile, root_path: Option<&str>) {
        let image = Pixmap::new_file(&Fi::from_file(file.clone()));

        let mut name = file.get_absolute_path().replace('\\', "/");

        // Strip root dir off front of image path.
        if let Some(root_path) = root_path {
            if !name.starts_with(root_path) {
                panic!("RuntimeException: Path '{name}' does not start with root: {root_path}");
            }
            name = name[root_path.len()..].to_string();
        }

        // Strip extension.
        if let Some(dot_index) = name.rfind('.') {
            name.truncate(dot_index);
        }

        self.add_image_shared(Rc::new(image), &name);
    }

    /// The image will be kept in-memory during packing. (`addImage(Pixmap image, String name)`)
    /// @see #addImage(File, String)
    pub fn add_image(&mut self, image: Pixmap, name: &str) -> Option<Rect> {
        self.add_image_shared(Rc::new(image), name)
    }

    /// `addImage(Pixmap image, String name)` for an image shared with the caller.
    pub fn add_image_shared(&mut self, image: Rc<Pixmap>, name: &str) -> Option<Rect> {
        let Some(rect) = self.process_image(image, name) else {
            if !self.settings.silent {
                println!("Ignoring blank input image: {name}");
            }
            return None;
        };

        if self.settings.alias {
            let crc = hash(&rect.get_image(self));
            if let Some(existing) = self.crcs.get(&crc) {
                if !self.settings.silent && self.settings.print_aliases {
                    println!("{} (alias of {})", rect.name.as_deref().unwrap_or("null"), existing.name.as_deref().unwrap_or("null"));
                }
                existing.aliases.borrow_mut().push(Alias::new(&rect));
                return None;
            }
            self.crcs.insert(crc, rect.clone());
        }

        self.rects.push(rect.clone());
        Some(rect)
    }

    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
    }

    pub fn set_resampling(&mut self, resampling: bool) {
        self.resampling = resampling;
    }

    /// The rects to pack (modified by the packer, as the Java `Seq` is).
    pub fn get_images(&mut self) -> &mut Vec<Rect> {
        &mut self.rects
    }

    pub fn clear(&mut self) {
        self.rects.clear();
        self.crcs.clear();
    }

    /// Returns a rect for the image describing the texture region to be packed, or null if the image should not be packed.
    pub(crate) fn process_image(&self, image: Rc<Pixmap>, name: &str) -> Option<Rect> {
        if self.scale <= 0.0 {
            panic!("IllegalArgumentException: scale cannot be <= 0: {}", arc_core::rt::java::float_to_string(self.scale));
        }

        let mut image = image;
        let mut name = name.to_string();
        let mut width = image.width;
        let mut height = image.height;

        let is_patch = name.ends_with(".9");
        let mut splits = None;
        let mut pads = None;
        let mut rect;
        if is_patch {
            // Strip ".9" from file name, read ninepatch split pixels, and strip ninepatch split pixels.
            name.truncate(name.len() - 2);
            splits = self.get_splits(&image, &name);
            pads = self.get_pads(&image, &name, splits);
            // Strip split pixels.
            width -= 2;
            height -= 2;
            let mut new_image = Pixmap::new(width, height);
            new_image.draw_full(&image, 1, 1, width + 1, height + 1, 0, 0, width, height);
            image = Rc::new(new_image);
        }

        // Scale image.
        if self.scale != 1.0 {
            width = 1.max(math_round_f(width as f32 * self.scale));
            height = 1.max(math_round_f(height as f32 * self.scale));
            let mut new_image = Pixmap::new(width, height);
            new_image.draw_sized_filter(&image, 0, 0, width, height, self.resampling);
            image = Rc::new(new_image);
        }

        if is_patch {
            // Ninepatches aren't rotated or whitespace stripped.
            rect = Rect::from_source(&image, 0, 0, width, height, true);
            rect.splits = splits;
            rect.pads = pads;
            rect.can_rotate = false;
        } else {
            rect = self.strip_whitespace(&image, &name)?;
        }

        rect.name = Some(name);
        Some(rect)
    }

    /// Strips whitespace and returns the rect, or null if the image should be ignored.
    fn strip_whitespace(&self, source: &Rc<Pixmap>, name: &str) -> Option<Rect> {
        let settings = &self.settings;
        let thresh = settings.alpha_threshold;

        if settings.ignored_whitespace_strings.iter().any(|s| name.contains(s.as_str())) {
            return Some(Rect::from_source(source, 0, 0, source.width, source.height, false));
        }

        if settings.strip_whitespace_center && source.width > 3 && source.height > 3 {
            let mut crop_x = 0;
            let mut crop_y = 0;
            let max_crop = source.width.min(source.height) / 2 - 1;
            'outer: while crop_y < max_crop {
                //bottom and top
                for x in 0..source.width {
                    if source.get_a(x, crop_y) > thresh {
                        break 'outer;
                    }
                    if source.get_a(x, source.height - 1 - crop_y) > thresh {
                        break 'outer;
                    }
                }

                crop_y += 1;
            }

            'outer: while crop_x < max_crop {
                //sides
                for y in 0..source.height {
                    if source.get_a(crop_x, y) > thresh {
                        break 'outer;
                    }
                    if source.get_a(source.width - 1 - crop_x, y) > thresh {
                        break 'outer;
                    }
                }

                crop_x += 1;
            }

            //add a pixel of padding
            let real_crop_x = (crop_x - 1).max(0);
            let real_crop_y = (crop_y - 1).max(0);

            if real_crop_x > 0 || real_crop_y > 0 {
                return Some(Rect::from_source(
                    source,
                    real_crop_x,
                    real_crop_y,
                    source.width - real_crop_x * 2,
                    source.height - real_crop_y * 2,
                    false,
                ));
            }
        }

        if !settings.strip_whitespace_x && !settings.strip_whitespace_y {
            return Some(Rect::from_source(source, 0, 0, source.width, source.height, false));
        }

        let mut top = 0;
        let mut bottom = source.height;
        if settings.strip_whitespace_y {
            'outer: for y in 0..source.height {
                for x in 0..source.width {
                    let alpha = source.get_a(x, y);
                    if alpha > thresh {
                        break 'outer;
                    }
                }
                top += 1;
            }
            let mut y = source.height;
            'outer: loop {
                y -= 1;
                if y < top {
                    break;
                }
                for x in 0..source.width {
                    let alpha = source.get_a(x, y);
                    if alpha > thresh {
                        break 'outer;
                    }
                }
                bottom -= 1;
            }
            // Leave 1px so nothing is copied into padding.
            if settings.duplicate_padding {
                if top > 0 {
                    top -= 1;
                }
                if bottom < source.height {
                    bottom += 1;
                }
            }
        }
        let mut left = 0;
        let mut right = source.width;
        if settings.strip_whitespace_x {
            'outer: for x in 0..source.width {
                for y in top..bottom {
                    let alpha = source.get_a(x, y);
                    if alpha > thresh {
                        break 'outer;
                    }
                }
                left += 1;
            }
            let mut x = source.width;
            'outer: loop {
                x -= 1;
                if x < left {
                    break;
                }
                for y in top..bottom {
                    let alpha = source.get_a(x, y);
                    if alpha > thresh {
                        break 'outer;
                    }
                }
                right -= 1;
            }
            // Leave 1px so nothing is copied into padding.
            if settings.duplicate_padding {
                if left > 0 {
                    left -= 1;
                }
                if right < source.width {
                    right += 1;
                }
            }
        }
        let new_width = right - left;
        let new_height = bottom - top;
        if new_width <= 0 || new_height <= 0 {
            if settings.ignore_blank_images {
                return None;
            } else {
                return Some(Rect::from_source(&Rc::new(Pixmap::new(1, 1)), 0, 0, 1, 1, false));
            }
        }
        Some(Rect::from_source(source, left, top, new_width, new_height, false))
    }

    /// Returns the splits, or null if the image had no splits or the splits were only a single region. Splits are an
    /// int[4] that has left, right, top, bottom.
    fn get_splits(&self, image: &Pixmap, name: &str) -> Option<[i32; 4]> {
        let mut start_x = get_split_point(image, name, 1, 0, true, true);
        let mut end_x = get_split_point(image, name, start_x, 0, false, true);
        let mut start_y = get_split_point(image, name, 0, 1, true, false);
        let mut end_y = get_split_point(image, name, 0, start_y, false, false);

        // Ensure pixels after the end are not invalid.
        get_split_point(image, name, end_x + 1, 0, true, true);
        get_split_point(image, name, 0, end_y + 1, true, false);

        // No splits, or all splits.
        if start_x == 0 && end_x == 0 && start_y == 0 && end_y == 0 {
            return None;
        }

        // Subtraction here is because the coordinates were computed before the 1px border was stripped.
        if start_x != 0 {
            start_x -= 1;
            end_x = image.get_width() - 2 - (end_x - 1);
        } else {
            // If no start point was ever found, we assume full stretch.
            end_x = image.get_width() - 2;
        }
        if start_y != 0 {
            start_y -= 1;
            end_y = image.get_height() - 2 - (end_y - 1);
        } else {
            // If no start point was ever found, we assume full stretch.
            end_y = image.get_height() - 2;
        }

        if self.scale != 1.0 {
            start_x = math_round_f(start_x as f32 * self.scale);
            end_x = math_round_f(end_x as f32 * self.scale);
            start_y = math_round_f(start_y as f32 * self.scale);
            end_y = math_round_f(end_y as f32 * self.scale);
        }

        Some([start_x, end_x, start_y, end_y])
    }

    /// Returns the pads, or null if the image had no pads or the pads match the splits. Pads are an int[4] that has left,
    /// right, top, bottom.
    fn get_pads(&self, image: &Pixmap, name: &str, splits: Option<[i32; 4]>) -> Option<[i32; 4]> {
        let bottom = image.height - 1;
        let right = image.width - 1;

        let mut start_x = get_split_point(image, name, 1, bottom, true, true);
        let mut start_y = get_split_point(image, name, right, 1, true, false);

        // No need to hunt for the end if a start was never found.
        let mut end_x = 0;
        let mut end_y = 0;
        if start_x != 0 {
            end_x = get_split_point(image, name, start_x + 1, bottom, false, true);
        }
        if start_y != 0 {
            end_y = get_split_point(image, name, right, start_y + 1, false, false);
        }

        // Ensure pixels after the end are not invalid.
        get_split_point(image, name, end_x + 1, bottom, true, true);
        get_split_point(image, name, right, end_y + 1, true, false);

        // No pads.
        if start_x == 0 && end_x == 0 && start_y == 0 && end_y == 0 {
            return None;
        }

        // -2 here is because the coordinates were computed before the 1px border was stripped.
        if start_x == 0 && end_x == 0 {
            start_x = -1;
            end_x = -1;
        } else if start_x > 0 {
            start_x -= 1;
            end_x = image.get_width() - 2 - (end_x - 1);
        } else {
            // If no start point was ever found, we assume full stretch.
            end_x = image.get_width() - 2;
        }
        if start_y == 0 && end_y == 0 {
            start_y = -1;
            end_y = -1;
        } else if start_y > 0 {
            start_y -= 1;
            end_y = image.get_height() - 2 - (end_y - 1);
        } else {
            // If no start point was ever found, we assume full stretch.
            end_y = image.get_height() - 2;
        }

        if self.scale != 1.0 {
            start_x = math_round_f(start_x as f32 * self.scale);
            end_x = math_round_f(end_x as f32 * self.scale);
            start_y = math_round_f(start_y as f32 * self.scale);
            end_y = math_round_f(end_y as f32 * self.scale);
        }

        let pads = [start_x, end_x, start_y, end_y];

        if splits == Some(pads) {
            return None;
        }

        Some(pads)
    }
}

/// Hunts for the start or end of a sequence of split pixels. Begins searching at (startX, startY) then follows along the x
/// or y axis (depending on value of xAxis) for the first non-transparent pixel if startPoint is true, or the first
/// transparent pixel if startPoint is false. Returns 0 if none found, as 0 is considered an invalid split point being in
/// the outer border which will be stripped.
fn get_split_point(image: &Pixmap, name: &str, start_x: i32, start_y: i32, start_point: bool, x_axis: bool) -> i32 {
    let mut next = if x_axis { start_x } else { start_y };
    let end = if x_axis { image.width } else { image.height };
    let break_a = if start_point { 255 } else { 0 };

    let mut x = start_x;
    let mut y = start_y;
    while next != end {
        if x_axis {
            x = next;
        } else {
            y = next;
        }

        let rgba = image.get(x, y);
        let (r, g, b, a) = (Color::ri(rgba), Color::gi(rgba), Color::bi(rgba), Color::ai(rgba));
        if a == break_a {
            return next;
        }

        if !start_point && (r != 0 || g != 0 || b != 0 || a != 255) {
            panic!("RuntimeException: Invalid {name} ninepatch split pixel at {x}, {y}, rgba: {r}, {g}, {b}, {a}");
        }

        next += 1;
    }

    0
}

/// SHA-1 of the pixels, width and height, as `new BigInteger(1, digest).toString(16)`.
fn hash(image: &Pixmap) -> String {
    let mut digest = Sha1::new();

    let width = image.width;
    let height = image.height;

    digest.update(image.get_pixels().as_slice());

    hash_int(&mut digest, width);
    hash_int(&mut digest, height);

    let bytes = digest.finalize();
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let trimmed = hex.trim_start_matches('0');
    if trimmed.is_empty() { "0".to_string() } else { trimmed.to_string() }
}

fn hash_int(digest: &mut Sha1, value: i32) {
    digest.update([(value >> 24) as u8, (value >> 16) as u8, (value >> 8) as u8, value as u8]);
}
