// port of: Arc-160.8/extensions/packer/src/arc/packer/GridPacker.java

//! @author Nathan Sweet

use crate::packer::texture_packer::{Packer, Page, Rect, Settings};

pub struct GridPacker {
    settings: Settings,
}

impl GridPacker {
    pub fn new(settings: Settings) -> Self {
        GridPacker { settings }
    }

    fn pack_page(&self, input_rects: &mut Vec<Rect>, cell_width: i32, cell_height: i32, max_width: i32, max_height: i32) -> Page {
        let mut page = Page::default();

        let n = input_rects.len() as i32;
        let mut x = 0;
        let mut y = 0;
        let mut i = n - 1;
        while i >= 0 {
            if x + cell_width > max_width {
                y += cell_height;
                if y > max_height - cell_height {
                    break;
                }
                x = 0;
            }
            let mut rect = input_rects.remove(i as usize);
            rect.x = x;
            rect.y = y;
            rect.width += self.settings.padding_x;
            rect.height += self.settings.padding_y;
            page.output_rects.push(rect);
            x += cell_width;
            page.width = page.width.max(x);
            page.height = page.height.max(y + cell_height);
            i -= 1;
        }

        // Flip so rows start at top.
        for i in (0..page.output_rects.len()).rev() {
            let height = page.height;
            let rect = &mut page.output_rects[i];
            rect.y = height - rect.y - rect.height;
        }
        page
    }
}

impl Packer for GridPacker {
    fn pack(&mut self, input_rects: &mut Vec<Rect>) -> Vec<Page> {
        let settings = &self.settings;
        if !settings.silent {
            print!("| Packing");
        }

        // Rects are packed with right and top padding, so the max size is increased to match. After packing the padding
        // is subtracted from the page size.
        let padding_x = settings.padding_x;
        let padding_y = settings.padding_y;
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
        let max_width = settings.max_width + adjust_x;
        let max_height = settings.max_height + adjust_y;

        let mut cell_width = 0;
        let mut cell_height = 0;
        for rect in input_rects.iter() {
            cell_width = cell_width.max(rect.width);
            cell_height = cell_height.max(rect.height);
        }
        cell_width += padding_x;
        cell_height += padding_y;

        input_rects.reverse();

        let mut pages = Vec::new();
        while !input_rects.is_empty() {
            let mut page = self.pack_page(input_rects, cell_width, cell_height, max_width, max_height);
            page.width -= padding_x;
            page.height -= padding_y;
            pages.push(page);
        }
        pages
    }
}
