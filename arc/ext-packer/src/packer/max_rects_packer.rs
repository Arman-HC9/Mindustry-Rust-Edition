// port of: Arc-160.8/extensions/packer/src/arc/packer/MaxRectsPacker.java

//! Packs pages of images using the maximal rectangles bin packing algorithm by Jukka Jylänki. A brute force binary search
//! is used to pack into the smallest bin possible.
//! @author Nathan Sweet
//!
//! Port notes: Arc's `Sort` is a stable TimSort, `sort_by` is stable too, so equal keys keep the same order.

use arc_core::rt::fdlibm;
use arc_core::rt::java::string_compare_to;

use crate::packer::texture_packer::{Packer, Page, Rect, Settings};

arc_core::java_enum! {
    pub enum FreeRectChoiceHeuristic {
        /// BSSF: Positions the rectangle against the short side of a free rectangle into which it fits the best.
        BestShortSideFit,
        /// BLSF: Positions the rectangle against the long side of a free rectangle into which it fits the best.
        BestLongSideFit,
        /// BAF: Positions the rectangle into the smallest free rect into which it fits.
        BestAreaFit,
        /// BL: Does the Tetris placement.
        BottomLeftRule,
        /// CP: Choosest the placement where the rectangle touches other rects as much as possible.
        ContactPointRule,
    }
}

pub struct MaxRectsPacker {
    pub(crate) settings: Settings,
    methods: &'static [FreeRectChoiceHeuristic],
    max_rects: MaxRects,
}

impl MaxRectsPacker {
    pub fn new(settings: Settings) -> Self {
        if settings.min_width > settings.max_width {
            panic!("RuntimeException: Page min width cannot be higher than max width.");
        }
        if settings.min_height > settings.max_height {
            panic!("RuntimeException: Page min height cannot be higher than max height.");
        }
        MaxRectsPacker {
            methods: FreeRectChoiceHeuristic::values(),
            max_rects: MaxRects::new(settings.padding_x, settings.padding_y, settings.rotation),
            settings,
        }
    }

    fn rect_comparator(&self, o1: &Rect, o2: &Rect) -> i32 {
        let f = self.settings.flatten_paths;
        string_compare_to(&Rect::get_atlas_name(o1.name.as_deref().unwrap(), f), &Rect::get_atlas_name(o2.name.as_deref().unwrap(), f))
    }

    fn pack_page(&mut self, input_rects: &[Rect]) -> Page {
        let settings = self.settings.clone();
        let padding_x = settings.padding_x;
        let padding_y = settings.padding_y;
        let mut max_width = settings.max_width as f32;
        let mut max_height = settings.max_height as f32;
        let mut edge_pad_x = false;
        let mut edge_pad_y = false;
        if settings.edge_padding {
            if settings.duplicate_padding {
                max_width -= padding_x as f32;
                max_height -= padding_y as f32;
            } else {
                max_width -= (padding_x * 2) as f32;
                max_height -= (padding_y * 2) as f32;
            }
            edge_pad_x = padding_x > 0;
            edge_pad_y = padding_y > 0;
        }

        // Find min size.
        let mut min_width = i32::MAX;
        let mut min_height = i32::MAX;
        for rect in input_rects {
            let width = rect.width - padding_x;
            let height = rect.height - padding_y;
            min_width = min_width.min(width);
            min_height = min_height.min(height);
            let (wf, hf) = (width as f32, height as f32);
            let name = rect.name.as_deref().unwrap_or("null");
            if settings.rotation {
                if (wf > max_width || hf > max_height) && (wf > max_height || hf > max_width) {
                    let padding_message =
                        if edge_pad_x || edge_pad_y { format!(" and edge padding {padding_x}*2,{padding_y}*2") } else { String::new() };
                    panic!(
                        "RuntimeException: Image does not fit with max page size {}x{}{padding_message}: {name}[{width},{height}]",
                        settings.max_width, settings.max_height
                    );
                }
            } else {
                if wf > max_width {
                    let padding_message = if edge_pad_x { format!(" and X edge padding {padding_x}*2") } else { String::new() };
                    panic!(
                        "RuntimeException: Image does not fit with max page width {}{padding_message}: {name}[{width},{height}]",
                        settings.max_width
                    );
                }
                if hf > max_height {
                    let padding_message = if edge_pad_y { format!(" and Y edge padding {padding_y}*2") } else { String::new() };
                    panic!(
                        "RuntimeException: Image does not fit in max page height {}{padding_message}: {name}[{width},{height}]",
                        settings.max_height
                    );
                }
            }
        }
        min_width = min_width.max(settings.min_width);
        min_height = min_height.max(settings.min_height);

        // BinarySearch uses the max size. Rects are packed with right and top padding, so the max size is increased to
        // match. After packing the padding is subtracted from the page size.
        let mut adjust_x = padding_x;
        let mut adjust_y = padding_y;
        if settings.edge_padding {
            if settings.duplicate_padding {
                adjust_x -= padding_x;
                adjust_y -= padding_y;
            } else {
                adjust_x -= padding_x * 2;
                adjust_y -= padding_y * 2;
            }
        }

        if !settings.silent {
            print!("| Packing");
        }

        // Find the minimal page size that fits all rects.
        let mut best_result: Option<Page> = None;
        if settings.square {
            let min_size = min_width.max(min_height);
            let max_size = settings.max_width.min(settings.max_height);
            let mut size_search = BinarySearch::new(min_size, max_size, if settings.fast { 25 } else { 15 }, settings.pot, settings.multiple_of_four);
            let mut size = size_search.reset();
            let mut i = 0;
            while size != -1 {
                let result = self.pack_at_size(true, size + adjust_x, size + adjust_y, input_rects);
                if !settings.silent {
                    i += 1;
                    if i % 70 == 0 {
                        println!();
                    }
                    print!(".");
                }
                let failed = result.is_none();
                best_result = get_best(best_result, result);
                size = size_search.next(failed);
            }
            if !settings.silent {
                println!();
            }
            // Rects don't fit on one page. Fill a whole page and return.
            let mut best = match best_result {
                Some(b) => b,
                None => self.pack_at_size(false, max_size + adjust_x, max_size + adjust_y, input_rects).expect("NullPointerException"),
            };
            best.output_rects.sort_by(|a, b| self.rect_comparator(a, b).cmp(&0));
            best.width = best.width.max(best.height) - padding_x;
            best.height = best.width.max(best.height) - padding_y;
            best
        } else {
            let fuzz = if settings.fast { 25 } else { 15 };
            let mut width_search = BinarySearch::new(min_width, settings.max_width, fuzz, settings.pot, settings.multiple_of_four);
            let mut height_search = BinarySearch::new(min_height, settings.max_height, fuzz, settings.pot, settings.multiple_of_four);
            let mut width = width_search.reset();
            let mut i = 0;
            let mut height = if settings.square { width } else { height_search.reset() };
            loop {
                let mut best_width_result: Option<Page> = None;
                while width != -1 {
                    let result = self.pack_at_size(true, width + adjust_x, height + adjust_y, input_rects);
                    if !settings.silent {
                        i += 1;
                        if i % 70 == 0 {
                            println!();
                        }
                        print!(".");
                    }
                    let failed = result.is_none();
                    best_width_result = get_best(best_width_result, result);
                    width = width_search.next(failed);
                    if settings.square {
                        height = width;
                    }
                }
                let failed = best_width_result.is_none();
                best_result = get_best(best_result, best_width_result);
                if settings.square {
                    break;
                }
                height = height_search.next(failed);
                if height == -1 {
                    break;
                }
                width = width_search.reset();
            }
            if !settings.silent {
                println!();
            }
            // Rects don't fit on one page. Fill a whole page and return.
            let mut best = match best_result {
                Some(b) => b,
                None => self
                    .pack_at_size(false, settings.max_width + adjust_x, settings.max_height + adjust_y, input_rects)
                    .expect("NullPointerException"),
            };
            best.output_rects.sort_by(|a, b| self.rect_comparator(a, b).cmp(&0));
            best.width -= padding_x;
            best.height -= padding_y;
            best
        }
    }

    /// @param fully If true, the only results that pack all rects will be considered. If false, all results are
    /// considered, not all rects may be packed.
    fn pack_at_size(&mut self, fully: bool, width: i32, height: i32, input_rects: &[Rect]) -> Option<Page> {
        let mut best_result: Option<Page> = None;
        for &method in self.methods {
            self.max_rects.init(width, height);
            let result = if !self.settings.fast {
                self.max_rects.pack(input_rects, method)
            } else {
                let mut remaining = Vec::new();
                let nn = input_rects.len();
                let mut ii = 0;
                while ii < nn {
                    let rect = &input_rects[ii];
                    if self.max_rects.insert(rect, method).is_none() {
                        while ii < nn {
                            remaining.push(input_rects[ii].clone());
                            ii += 1;
                        }
                    }
                    ii += 1;
                }
                let mut result = self.max_rects.get_result();
                result.remaining_rects = remaining;
                result
            };
            if fully && !result.remaining_rects.is_empty() {
                continue;
            }
            if result.output_rects.is_empty() {
                continue;
            }
            best_result = get_best(best_result, Some(result));
        }
        best_result
    }
}

impl Packer for MaxRectsPacker {
    fn pack(&mut self, input_rects: &mut Vec<Rect>) -> Vec<Page> {
        for rect in input_rects.iter_mut() {
            rect.width += self.settings.padding_x;
            rect.height += self.settings.padding_y;
        }

        if self.settings.fast {
            if self.settings.rotation {
                // Sort by longest side if rotation is enabled.
                input_rects.sort_by(|o1, o2| {
                    let n1 = o1.width.max(o1.height);
                    let n2 = o2.width.max(o2.height);
                    (n2 - n1).cmp(&0)
                });
            } else {
                // Sort only by width (largest to smallest) if rotation is disabled.
                input_rects.sort_by(|o1, o2| (o2.width - o1.width).cmp(&0));
            }
        }

        let mut pages = Vec::new();
        let mut input: Vec<Rect> = input_rects.clone();
        while !input.is_empty() {
            let mut result = self.pack_page(&input);
            input = std::mem::take(&mut result.remaining_rects);
            pages.push(result);
        }
        pages
    }
}

fn get_best(result1: Option<Page>, result2: Option<Page>) -> Option<Page> {
    match (result1, result2) {
        (None, r2) => r2,
        (r1, None) => r1,
        (Some(r1), Some(r2)) => Some(if r1.occupancy > r2.occupancy { r1 } else { r2 }),
    }
}

pub(crate) struct BinarySearch {
    pot: bool,
    mod4: bool,
    min: i32,
    max: i32,
    fuzziness: i32,
    low: i32,
    high: i32,
    current: i32,
}

impl BinarySearch {
    pub fn new(min: i32, max: i32, fuzziness: i32, pot: bool, mod4: bool) -> Self {
        let (min, max) = if pot {
            (
                (fdlibm::log(arc_core::math::mathf::Mathf::next_power_of_two(min) as f64) / fdlibm::log(2.0)) as i32,
                (fdlibm::log(arc_core::math::mathf::Mathf::next_power_of_two(max) as f64) / fdlibm::log(2.0)) as i32,
            )
        } else if mod4 {
            (if min % 4 == 0 { min } else { min + 4 - (min % 4) }, if max % 4 == 0 { max } else { max + 4 - (max % 4) })
        } else {
            (min, max)
        };
        BinarySearch { pot, mod4, min, max, fuzziness: if pot { 0 } else { fuzziness }, low: 0, high: 0, current: 0 }
    }

    pub fn reset(&mut self) -> i32 {
        self.low = self.min;
        self.high = self.max;
        self.current = (self.low.wrapping_add(self.high) as u32 >> 1) as i32;
        self.value()
    }

    fn value(&self) -> i32 {
        if self.pot {
            return fdlibm::pow(2.0, self.current as f64) as i32;
        }
        if self.mod4 {
            return if self.current % 4 == 0 { self.current } else { self.current + 4 - (self.current % 4) };
        }
        self.current
    }

    pub fn next(&mut self, result: bool) -> i32 {
        if self.low >= self.high {
            return -1;
        }
        if result {
            self.low = self.current + 1;
        } else {
            self.high = self.current - 1;
        }
        self.current = (self.low.wrapping_add(self.high) as u32 >> 1) as i32;
        if (self.low - self.high).abs() < self.fuzziness {
            return -1;
        }
        self.value()
    }
}

/// Maximal rectangles bin packing algorithm. Adapted from this C++ public domain source:
/// http://clb.demon.fi/projects/even-more-rectangle-bin-packing
/// @author Jukka Jylänki
/// @author Nathan Sweet
struct MaxRects {
    padding_x: i32,
    padding_y: i32,
    rotation: bool,
    bin_width: i32,
    bin_height: i32,
    used_rectangles: Vec<Rect>,
    free_rectangles: Vec<Rect>,
    rectangles_to_check_when_pruning: Vec<Rect>,
}

impl MaxRects {
    fn new(padding_x: i32, padding_y: i32, rotation: bool) -> Self {
        MaxRects {
            padding_x,
            padding_y,
            rotation,
            bin_width: 0,
            bin_height: 0,
            used_rectangles: Vec::new(),
            free_rectangles: Vec::new(),
            rectangles_to_check_when_pruning: Vec::new(),
        }
    }

    fn init(&mut self, width: i32, height: i32) {
        self.bin_width = width;
        self.bin_height = height;

        self.used_rectangles.clear();
        self.free_rectangles.clear();
        let mut n = Rect::new();
        n.x = 0;
        n.y = 0;
        n.width = width;
        n.height = height;
        self.free_rectangles.push(n);
    }

    /// Packs a single image. Order is defined externally.
    fn insert(&mut self, rect: &Rect, method: FreeRectChoiceHeuristic) -> Option<Rect> {
        let new_node = self.score_rect(rect, method);
        if new_node.height == 0 {
            return None;
        }

        self.split_and_prune(&new_node);

        let mut best_node = Rect::new();
        best_node.set(rect);
        best_node.score1 = new_node.score1;
        best_node.score2 = new_node.score2;
        best_node.x = new_node.x;
        best_node.y = new_node.y;
        best_node.width = new_node.width;
        best_node.height = new_node.height;
        best_node.rotated = new_node.rotated;

        self.used_rectangles.push(best_node.clone());
        Some(best_node)
    }

    /// The free-list update shared by `insert` and `placeRect`.
    fn split_and_prune(&mut self, node: &Rect) {
        let mut num_rectangles_to_process = self.free_rectangles.len();
        let mut i = 0;
        while i < num_rectangles_to_process {
            let free = self.free_rectangles[i].clone();
            if self.split_free_node(&free, node) {
                self.free_rectangles.remove(i);
                num_rectangles_to_process -= 1;
            } else {
                i += 1;
            }
        }

        self.prune_free_list();
    }

    /// For each rectangle, packs each one then chooses the best and packs that. Slow!
    fn pack(&mut self, rects: &[Rect], method: FreeRectChoiceHeuristic) -> Page {
        let mut rects: Vec<Rect> = rects.to_vec();
        while !rects.is_empty() {
            let mut best_rect_index: i32 = -1;
            let mut best_node = Rect::new();
            best_node.score1 = i32::MAX;
            best_node.score2 = i32::MAX;

            // Find the next rectangle that packs best.
            for i in 0..rects.len() {
                let new_node = self.score_rect(&rects[i], method);
                if new_node.score1 < best_node.score1 || (new_node.score1 == best_node.score1 && new_node.score2 < best_node.score2) {
                    best_node.set(&rects[i]);
                    best_node.score1 = new_node.score1;
                    best_node.score2 = new_node.score2;
                    best_node.x = new_node.x;
                    best_node.y = new_node.y;
                    best_node.width = new_node.width;
                    best_node.height = new_node.height;
                    best_node.rotated = new_node.rotated;
                    best_rect_index = i as i32;
                }
            }

            if best_rect_index == -1 {
                break;
            }

            self.place_rect(best_node);
            rects.remove(best_rect_index as usize);
        }

        let mut result = self.get_result();
        result.remaining_rects = rects;
        result
    }

    fn get_result(&self) -> Page {
        let mut w = 0;
        let mut h = 0;
        for rect in &self.used_rectangles {
            w = w.max(rect.x + rect.width);
            h = h.max(rect.y + rect.height);
        }
        Page { output_rects: self.used_rectangles.clone(), occupancy: self.get_occupancy(), width: w, height: h, ..Page::default() }
    }

    fn place_rect(&mut self, node: Rect) {
        self.split_and_prune(&node);

        self.used_rectangles.push(node);
    }

    fn score_rect(&self, rect: &Rect, method: FreeRectChoiceHeuristic) -> Rect {
        let width = rect.width;
        let height = rect.height;
        let rotated_width = height - self.padding_y + self.padding_x;
        let rotated_height = width - self.padding_x + self.padding_y;
        let rotate = rect.can_rotate && self.rotation;

        let mut new_node = match method {
            FreeRectChoiceHeuristic::BestShortSideFit => {
                self.find_position_for_new_node_best_short_side_fit(width, height, rotated_width, rotated_height, rotate)
            }
            FreeRectChoiceHeuristic::BottomLeftRule => self.find_position_for_new_node_bottom_left(width, height, rotated_width, rotated_height, rotate),
            FreeRectChoiceHeuristic::ContactPointRule => {
                let mut n = self.find_position_for_new_node_contact_point(width, height, rotated_width, rotated_height, rotate);
                n.score1 = n.score1.wrapping_neg(); // Reverse since we are minimizing, but for contact point score bigger is better.
                n
            }
            FreeRectChoiceHeuristic::BestLongSideFit => {
                self.find_position_for_new_node_best_long_side_fit(width, height, rotated_width, rotated_height, rotate)
            }
            FreeRectChoiceHeuristic::BestAreaFit => self.find_position_for_new_node_best_area_fit(width, height, rotated_width, rotated_height, rotate),
        };

        // Cannot fit the current rectangle.
        if new_node.height == 0 {
            new_node.score1 = i32::MAX;
            new_node.score2 = i32::MAX;
        }

        new_node
    }

    /// Computes the ratio of used surface area.
    fn get_occupancy(&self) -> f32 {
        let mut used_surface_area: i32 = 0;
        for r in &self.used_rectangles {
            used_surface_area = used_surface_area.wrapping_add(r.width.wrapping_mul(r.height));
        }
        used_surface_area as f32 / self.bin_width.wrapping_mul(self.bin_height) as f32
    }

    fn find_position_for_new_node_bottom_left(&self, width: i32, height: i32, rotated_width: i32, rotated_height: i32, rotate: bool) -> Rect {
        let mut best_node = Rect::new();

        best_node.score1 = i32::MAX; // best y, score2 is best x

        for free in &self.free_rectangles {
            // Try to place the rectangle in upright (non-rotated) orientation.
            if free.width >= width && free.height >= height {
                let top_side_y = free.y + height;
                if top_side_y < best_node.score1 || (top_side_y == best_node.score1 && free.x < best_node.score2) {
                    best_node.x = free.x;
                    best_node.y = free.y;
                    best_node.width = width;
                    best_node.height = height;
                    best_node.score1 = top_side_y;
                    best_node.score2 = free.x;
                    best_node.rotated = false;
                }
            }
            if rotate && free.width >= rotated_width && free.height >= rotated_height {
                let top_side_y = free.y + rotated_height;
                if top_side_y < best_node.score1 || (top_side_y == best_node.score1 && free.x < best_node.score2) {
                    best_node.x = free.x;
                    best_node.y = free.y;
                    best_node.width = rotated_width;
                    best_node.height = rotated_height;
                    best_node.score1 = top_side_y;
                    best_node.score2 = free.x;
                    best_node.rotated = true;
                }
            }
        }
        best_node
    }

    fn find_position_for_new_node_best_short_side_fit(
        &self,
        width: i32,
        height: i32,
        rotated_width: i32,
        rotated_height: i32,
        rotate: bool,
    ) -> Rect {
        let mut best_node = Rect::new();
        best_node.score1 = i32::MAX;

        for free in &self.free_rectangles {
            // Try to place the rectangle in upright (non-rotated) orientation.
            if free.width >= width && free.height >= height {
                let leftover_horiz = (free.width - width).abs();
                let leftover_vert = (free.height - height).abs();
                let short_side_fit = leftover_horiz.min(leftover_vert);
                let long_side_fit = leftover_horiz.max(leftover_vert);

                if short_side_fit < best_node.score1 || (short_side_fit == best_node.score1 && long_side_fit < best_node.score2) {
                    best_node.x = free.x;
                    best_node.y = free.y;
                    best_node.width = width;
                    best_node.height = height;
                    best_node.score1 = short_side_fit;
                    best_node.score2 = long_side_fit;
                    best_node.rotated = false;
                }
            }

            if rotate && free.width >= rotated_width && free.height >= rotated_height {
                let flipped_leftover_horiz = (free.width - rotated_width).abs();
                let flipped_leftover_vert = (free.height - rotated_height).abs();
                let flipped_short_side_fit = flipped_leftover_horiz.min(flipped_leftover_vert);
                let flipped_long_side_fit = flipped_leftover_horiz.max(flipped_leftover_vert);

                if flipped_short_side_fit < best_node.score1
                    || (flipped_short_side_fit == best_node.score1 && flipped_long_side_fit < best_node.score2)
                {
                    best_node.x = free.x;
                    best_node.y = free.y;
                    best_node.width = rotated_width;
                    best_node.height = rotated_height;
                    best_node.score1 = flipped_short_side_fit;
                    best_node.score2 = flipped_long_side_fit;
                    best_node.rotated = true;
                }
            }
        }

        best_node
    }

    fn find_position_for_new_node_best_long_side_fit(
        &self,
        width: i32,
        height: i32,
        rotated_width: i32,
        rotated_height: i32,
        rotate: bool,
    ) -> Rect {
        let mut best_node = Rect::new();

        best_node.score2 = i32::MAX;

        for free in &self.free_rectangles {
            // Try to place the rectangle in upright (non-rotated) orientation.
            if free.width >= width && free.height >= height {
                let leftover_horiz = (free.width - width).abs();
                let leftover_vert = (free.height - height).abs();
                let short_side_fit = leftover_horiz.min(leftover_vert);
                let long_side_fit = leftover_horiz.max(leftover_vert);

                if long_side_fit < best_node.score2 || (long_side_fit == best_node.score2 && short_side_fit < best_node.score1) {
                    best_node.x = free.x;
                    best_node.y = free.y;
                    best_node.width = width;
                    best_node.height = height;
                    best_node.score1 = short_side_fit;
                    best_node.score2 = long_side_fit;
                    best_node.rotated = false;
                }
            }

            if rotate && free.width >= rotated_width && free.height >= rotated_height {
                let leftover_horiz = (free.width - rotated_width).abs();
                let leftover_vert = (free.height - rotated_height).abs();
                let short_side_fit = leftover_horiz.min(leftover_vert);
                let long_side_fit = leftover_horiz.max(leftover_vert);

                if long_side_fit < best_node.score2 || (long_side_fit == best_node.score2 && short_side_fit < best_node.score1) {
                    best_node.x = free.x;
                    best_node.y = free.y;
                    best_node.width = rotated_width;
                    best_node.height = rotated_height;
                    best_node.score1 = short_side_fit;
                    best_node.score2 = long_side_fit;
                    best_node.rotated = true;
                }
            }
        }
        best_node
    }

    fn find_position_for_new_node_best_area_fit(&self, width: i32, height: i32, rotated_width: i32, rotated_height: i32, rotate: bool) -> Rect {
        let mut best_node = Rect::new();

        best_node.score1 = i32::MAX; // best area fit, score2 is best short side fit

        for free in &self.free_rectangles {
            let area_fit = free.width.wrapping_mul(free.height).wrapping_sub(width.wrapping_mul(height));

            // Try to place the rectangle in upright (non-rotated) orientation.
            if free.width >= width && free.height >= height {
                let leftover_horiz = (free.width - width).abs();
                let leftover_vert = (free.height - height).abs();
                let short_side_fit = leftover_horiz.min(leftover_vert);

                if area_fit < best_node.score1 || (area_fit == best_node.score1 && short_side_fit < best_node.score2) {
                    best_node.x = free.x;
                    best_node.y = free.y;
                    best_node.width = width;
                    best_node.height = height;
                    best_node.score2 = short_side_fit;
                    best_node.score1 = area_fit;
                    best_node.rotated = false;
                }
            }

            if rotate && free.width >= rotated_width && free.height >= rotated_height {
                let leftover_horiz = (free.width - rotated_width).abs();
                let leftover_vert = (free.height - rotated_height).abs();
                let short_side_fit = leftover_horiz.min(leftover_vert);

                if area_fit < best_node.score1 || (area_fit == best_node.score1 && short_side_fit < best_node.score2) {
                    best_node.x = free.x;
                    best_node.y = free.y;
                    best_node.width = rotated_width;
                    best_node.height = rotated_height;
                    best_node.score2 = short_side_fit;
                    best_node.score1 = area_fit;
                    best_node.rotated = true;
                }
            }
        }
        best_node
    }

    /// Returns 0 if the two intervals i1 and i2 are disjoint, or the length of their overlap otherwise.
    fn common_interval_length(i1start: i32, i1end: i32, i2start: i32, i2end: i32) -> i32 {
        if i1end < i2start || i2end < i1start {
            return 0;
        }
        i1end.min(i2end) - i1start.max(i2start)
    }

    fn contact_point_score_node(&self, x: i32, y: i32, width: i32, height: i32) -> i32 {
        let mut score = 0;

        if x == 0 || x + width == self.bin_width {
            score += height;
        }
        if y == 0 || y + height == self.bin_height {
            score += width;
        }

        for rect in &self.used_rectangles {
            if rect.x == x + width || rect.x + rect.width == x {
                score += Self::common_interval_length(rect.y, rect.y + rect.height, y, y + height);
            }
            if rect.y == y + height || rect.y + rect.height == y {
                score += Self::common_interval_length(rect.x, rect.x + rect.width, x, x + width);
            }
        }
        score
    }

    fn find_position_for_new_node_contact_point(&self, width: i32, height: i32, rotated_width: i32, rotated_height: i32, rotate: bool) -> Rect {
        let mut best_node = Rect::new();
        best_node.score1 = -1; // best contact score

        for free in &self.free_rectangles {
            // Try to place the rectangle in upright (non-rotated) orientation.
            if free.width >= width && free.height >= height {
                let score = self.contact_point_score_node(free.x, free.y, width, height);
                if score > best_node.score1 {
                    best_node.x = free.x;
                    best_node.y = free.y;
                    best_node.width = width;
                    best_node.height = height;
                    best_node.score1 = score;
                    best_node.rotated = false;
                }
            }
            if rotate && free.width >= rotated_width && free.height >= rotated_height {
                let score = self.contact_point_score_node(free.x, free.y, rotated_width, rotated_height);
                if score > best_node.score1 {
                    best_node.x = free.x;
                    best_node.y = free.y;
                    best_node.width = rotated_width;
                    best_node.height = rotated_height;
                    best_node.score1 = score;
                    best_node.rotated = true;
                }
            }
        }
        best_node
    }

    fn split_free_node(&mut self, free_node: &Rect, used_node: &Rect) -> bool {
        // Test with SAT if the rectangles even intersect.
        if used_node.x >= free_node.x + free_node.width
            || used_node.x + used_node.width <= free_node.x
            || used_node.y >= free_node.y + free_node.height
            || used_node.y + used_node.height <= free_node.y
        {
            return false;
        }

        if used_node.x < free_node.x + free_node.width && used_node.x + used_node.width > free_node.x {
            // New node at the top side of the used node.
            if used_node.y > free_node.y && used_node.y < free_node.y + free_node.height {
                let mut new_node = Rect::copy_of(free_node);
                new_node.height = used_node.y - new_node.y;
                self.free_rectangles.push(new_node.clone());
                self.rectangles_to_check_when_pruning.push(new_node);
            }

            // New node at the bottom side of the used node.
            if used_node.y + used_node.height < free_node.y + free_node.height {
                let mut new_node = Rect::copy_of(free_node);
                new_node.y = used_node.y + used_node.height;
                new_node.height = free_node.y + free_node.height - (used_node.y + used_node.height);
                self.free_rectangles.push(new_node.clone());
                self.rectangles_to_check_when_pruning.push(new_node);
            }
        }

        if used_node.y < free_node.y + free_node.height && used_node.y + used_node.height > free_node.y {
            // New node at the left side of the used node.
            if used_node.x > free_node.x && used_node.x < free_node.x + free_node.width {
                let mut new_node = Rect::copy_of(free_node);
                new_node.width = used_node.x - new_node.x;
                self.free_rectangles.push(new_node.clone());
                self.rectangles_to_check_when_pruning.push(new_node);
            }

            // New node at the right side of the used node.
            if used_node.x + used_node.width < free_node.x + free_node.width {
                let mut new_node = Rect::copy_of(free_node);
                new_node.x = used_node.x + used_node.width;
                new_node.width = free_node.x + free_node.width - (used_node.x + used_node.width);
                self.free_rectangles.push(new_node.clone());
                self.rectangles_to_check_when_pruning.push(new_node);
            }
        }

        true
    }

    fn prune_free_list(&mut self) {
        // (an IntSet in Java: only membership is used)
        let mut free_rectangles_to_remove = vec![false; self.free_rectangles.len()];
        let mut any = false;

        for checking_rectangle in &self.rectangles_to_check_when_pruning {
            for (i, rect) in self.free_rectangles.iter().enumerate() {
                if rect.id == checking_rectangle.id {
                    continue;
                }
                if Self::is_contained_in(rect, checking_rectangle) {
                    free_rectangles_to_remove[i] = true;
                    any = true;
                }
            }
        }

        self.rectangles_to_check_when_pruning.clear();

        if !any {
            return;
        }

        let temporary_free_rectangles = std::mem::take(&mut self.free_rectangles);
        for (i, r) in temporary_free_rectangles.into_iter().enumerate() {
            if !free_rectangles_to_remove[i] {
                self.free_rectangles.push(r);
            }
        }
    }

    fn is_contained_in(a: &Rect, b: &Rect) -> bool {
        a.x >= b.x && a.y >= b.y && a.x + a.width <= b.x + b.width && a.y + a.height <= b.y + b.height
    }
}
