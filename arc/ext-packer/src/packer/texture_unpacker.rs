// port of: Arc-160.8/extensions/packer/src/arc/packer/TextureUnpacker.java

//! Unpacks a texture atlas into individual image files.
//! @author Geert Konijnendijk
//! @author Nathan Sweet
//! @author Michael Bazos

use arc_core::files::fi::Fi;
use arc_core::graphics::color::blackRgba;
use arc_core::graphics::g2d::texture_atlas::{Region, TextureAtlasData};
use arc_core::graphics::pixmap::Pixmap;
use arc_core::rt::jfile::JFile;

const DEFAULT_OUTPUT_PATH: &str = "output";
const NINEPATCH_PADDING: i32 = 1;
const HELP: &str = "Usage: atlasFile [imageDir] [outputDir]";
const ATLAS_FILE_EXTENSION: &str = ".aatls";

#[derive(Default)]
pub struct TextureUnpacker;

impl TextureUnpacker {
    pub fn new() -> Self {
        TextureUnpacker
    }

    /// Checks the command line arguments for correctness.
    /// @return 0 If arguments are invalid, Number of arguments otherwise.
    fn parse_arguments(&self, args: &[String]) -> usize {
        let num_args = args.len();
        // check if number of args is right
        if num_args < 1 {
            return 0;
        }
        // check if the input file's extension is right
        let extension = args[0].ends_with(ATLAS_FILE_EXTENSION);
        // check if the directory names are valid
        let mut directory = true;
        if num_args >= 2 {
            directory = self.check_directory_validity(&args[1]);
        }
        if num_args == 3 {
            directory &= self.check_directory_validity(&args[2]);
        }
        if extension && directory {
            num_args
        } else {
            0
        }
    }

    fn check_directory_validity(&self, directory: &str) -> bool {
        // try to get the canonical path, if this fails the path is not valid
        JFile::new(directory).get_canonical_path().is_ok()
    }

    /// Splits an atlas into seperate image and ninepatch files.
    pub fn split_atlas(&self, atlas: &TextureAtlasData, output_dir: &str, quiet: bool) {
        // create the output directory if it did not exist yet
        let output_dir_file = JFile::new(output_dir);
        if !output_dir_file.exists() {
            output_dir_file.mkdirs();
            if !quiet {
                println!("Creating directory: {}", output_dir_file.get_path());
            }
        }

        for (page_index, page) in atlas.pages.iter().enumerate() {
            // load the image file belonging to this page as a Buffered Image
            let file = page.texture_file.file();
            if !file.exists() {
                panic!("RuntimeException: Unable to find atlas image: {}", file.get_absolute_path());
            }
            let img = Pixmap::new_file(&Fi::from_file(file));
            for region in atlas.regions.iter() {
                if !quiet {
                    println!(
                        "Processing image for {}: x[{}] y[{}] w[{}] h[{}], rotate[{}]",
                        region.name, region.left, region.top, region.width, region.height, region.rotate
                    );
                }

                // check if the page this region is in is currently loaded in a Buffered Image
                if region.page == page_index {
                    let mut split_image;
                    let extension;

                    // check if the region is a ninepatch or a normal image and delegate accordingly
                    if region.splits.is_none() {
                        split_image = self.extract_image(&img, region, 0);
                        if region.width != region.original_width || region.height != region.original_height {
                            let mut original_img = Pixmap::new(region.original_width, region.original_height);
                            original_img.draw_at(
                                &split_image,
                                region.offset_x as i32,
                                (region.original_height as f32 - region.height as f32 - region.offset_y) as i32,
                            );
                            split_image = original_img;
                        }
                        extension = ".png";
                    } else {
                        split_image = self.extract_nine_patch(&img, region);
                        extension = "9.png";
                    }

                    // check if the parent directories of this image file exist and create them if not
                    let img_output = JFile::with_parent(&output_dir_file, &format!("{}{extension}", region.name));
                    let img_dir = img_output.get_parent_file().unwrap_or_else(|| panic!("NullPointerException"));
                    if !img_dir.exists() {
                        if !quiet {
                            println!("Creating directory: {}", img_dir.get_path());
                        }
                        img_dir.mkdirs();
                    }

                    Fi::from_file(img_output).write_png(&split_image);
                }
            }
        }
    }

    /// Extract an image from a texture atlas.
    /// @param page The image file related to the page the region is in
    /// @param region The region to extract
    /// @param padding padding (in pixels) to apply to the image
    /// @return The extracted image
    fn extract_image(&self, page: &Pixmap, region: &Region, padding: i32) -> Pixmap {
        // get the needed part of the page and rotate if needed
        let split_image = page.crop(region.left, region.top, region.width, region.height);

        // draw the image to a bigger one if padding is needed
        if padding > 0 {
            let mut padded_image = Pixmap::new(split_image.get_width() + padding * 2, split_image.get_height() + padding * 2);
            padded_image.draw_at(&split_image, padding, padding);
            padded_image
        } else {
            split_image
        }
    }

    /// Extract a ninepatch from a texture atlas, according to the android specification.
    /// @param page The image file related to the page the region is in
    /// @param region The region to extract
    /// @see <a href="http://developer.android.com/guide/topics/graphics/2d-graphics.html#nine-patch">ninepatch specification</a>
    fn extract_nine_patch(&self, page: &Pixmap, region: &Region) -> Pixmap {
        let mut split_image = self.extract_image(page, region, NINEPATCH_PADDING);
        let splits = region.splits.unwrap();

        // Draw the four lines to save the ninepatch's padding and splits
        let start_x = splits[0] + NINEPATCH_PADDING;
        let end_x = region.width - splits[1] + NINEPATCH_PADDING - 1;
        let start_y = splits[2] + NINEPATCH_PADDING;
        let end_y = region.height - splits[3] + NINEPATCH_PADDING - 1;
        if end_x >= start_x {
            split_image.draw_line(start_x, 0, end_x, 0, blackRgba());
        }
        if end_y >= start_y {
            split_image.draw_line(0, start_y, 0, end_y, blackRgba());
        }
        if let Some(pads) = region.pads {
            let pad_start_x = pads[0] + NINEPATCH_PADDING;
            let pad_end_x = region.width - pads[1] + NINEPATCH_PADDING - 1;
            let pad_start_y = pads[2] + NINEPATCH_PADDING;
            let pad_end_y = region.height - pads[3] + NINEPATCH_PADDING - 1;
            let (w, h) = (split_image.get_width(), split_image.get_height());
            split_image.draw_line(pad_start_x, h - 1, pad_end_x, h - 1, blackRgba());
            split_image.draw_line(w - 1, pad_start_y, w - 1, pad_end_y, blackRgba());
        }

        split_image
    }

    /// `main(String[] args)`
    pub fn main(args: &[String]) {
        let unpacker = TextureUnpacker::new();

        let atlas_file;
        let mut image_dir = None;
        let mut output_dir = None;

        // parse the arguments and display the help text if there is a problem with the command line arguments
        match unpacker.parse_arguments(args) {
            0 => {
                println!("{HELP}");
                return;
            }
            n => {
                if n == 3 {
                    output_dir = Some(args[2].clone());
                }
                if n >= 2 {
                    image_dir = Some(args[1].clone());
                }
                atlas_file = Some(args[0].clone());
            }
        }

        let atlas_file = atlas_file.unwrap();
        let atlas_file_handle = JFile::new(&atlas_file).get_absolute_file();
        if !atlas_file_handle.exists() {
            panic!("RuntimeException: Atlas file not found: {}", atlas_file_handle.get_absolute_path());
        }
        let atlas_parent_path = atlas_file_handle.get_parent_file().unwrap().get_absolute_path();

        // Set the directory variables to a default when they weren't given in the variables
        let image_dir = image_dir.unwrap_or_else(|| atlas_parent_path.clone());
        let output_dir =
            output_dir.unwrap_or_else(|| JFile::with_parent(&JFile::new(&atlas_parent_path), DEFAULT_OUTPUT_PATH).get_absolute_path());

        // Opens the atlas file from the specified filename
        let atlas = TextureAtlasData::new(&Fi::new(&atlas_file), &Fi::new(&image_dir), false);
        unpacker.split_atlas(&atlas, &output_dir, false);
    }
}
