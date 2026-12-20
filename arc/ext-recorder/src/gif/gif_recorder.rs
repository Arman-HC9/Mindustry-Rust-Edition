// port of: Arc-160.8/extensions/recorder/src/arc/gif/GifRecorder.java

//! Records and saves GIFs.
//!
//! Port notes: the frames, the `saving` flag and the save progress are shared with the saving thread (`Arc` + mutex /
//! atomics). ffmpeg's output goes to the null device: Java leaves it unread in a pipe (`redirectErrorStream`), which
//! can only block ffmpeg.

use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use arc_core::assets::asset_descriptor::AssetType;
use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::font::Font;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::rect::Rect;
use arc_core::math::mathf::Mathf;
use arc_core::rt::date::{current_time_millis, simple_date_format};
use arc_core::rt::jregex;
use arc_core::rt::throwable::Throwable;
use arc_core::scene::ui::label::LabelStyle;
use arc_core::util::align::Align;
use arc_core::util::log::Log;
use arc_core::util::os::OS;
use arc_core::util::screen_utils::ScreenUtils;
use arc_core::util::strings::Strings;
use arc_core::util::threads::Threads;

const DEFAULT_SIZE: f32 = 300.0;

pub struct GifRecorder {
    pub resize_key: KeyCode,
    pub open_key: KeyCode,
    pub record_key: KeyCode,
    pub shift_key: KeyCode,
    pub switch_mode_key: KeyCode,
    pub speed_minus_key: KeyCode,
    pub speed_plus_key: KeyCode,

    pub output_mp4: bool,
    pub export_directory: Fi,
    pub speed_multiplier: f32,
    pub speed_modes: Vec<f32>,
    pub recordfps: i32,
    pub drift_speed: f32,
    pub bounds: Rect,
    pub recording: bool,
    pub open: bool,
    saving: Arc<AtomicBool>,

    offsetx: f32,
    offsety: f32,
    frames: Arc<Mutex<Vec<Vec<u8>>>>,
    frametime: f32,
    /// `saveprogress` (f32 bits)
    saveprogress: Arc<AtomicU32>,
}

impl Default for GifRecorder {
    fn default() -> Self {
        Self::new()
    }
}

impl GifRecorder {
    pub fn new() -> Self {
        GifRecorder {
            resize_key: KeyCode::controlLeft,
            open_key: KeyCode::e,
            record_key: KeyCode::t,
            shift_key: KeyCode::shiftLeft,
            switch_mode_key: KeyCode::f12,
            speed_minus_key: KeyCode::minus,
            speed_plus_key: KeyCode::plus,
            output_mp4: true,
            export_directory: if Core::has_files() { Core::files().local("gifs") } else { Fi::get("gifs") },
            speed_multiplier: 1.0,
            speed_modes: vec![0.1, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0],
            recordfps: 30,
            drift_speed: 1.0,
            bounds: Rect::new(-DEFAULT_SIZE / 2.0, -DEFAULT_SIZE / 2.0, DEFAULT_SIZE, DEFAULT_SIZE),
            recording: false,
            open: false,
            saving: Arc::new(AtomicBool::new(false)),
            offsetx: 0.0,
            offsety: 0.0,
            frames: Arc::new(Mutex::new(Vec::new())),
            frametime: 0.0,
            saveprogress: Arc::new(AtomicU32::new(0)),
        }
    }

    /// `saving`
    pub fn is_saving(&self) -> bool {
        self.saving.load(Ordering::SeqCst)
    }

    fn save_progress(&self) -> f32 {
        f32::from_bits(self.saveprogress.load(Ordering::SeqCst))
    }

    /// Updates the recorder and draws the GUI
    pub fn update(&mut self) {
        let wx = Core::graphics().get_width() as f32 / 2.0;
        let wy = Core::graphics().get_height() as f32 / 2.0;

        //save each frame when recording
        if self.recording {
            self.frametime += Core::graphics().get_delta_time() * 60.5 / self.speed_multiplier;
            if self.frametime >= (60.0 / self.recordfps as f32) {
                let frame = ScreenUtils::get_frame_buffer_pixels_area(
                    (self.bounds.x + self.offsetx + wx) as i32,
                    (self.bounds.y + self.offsety + wy) as i32,
                    self.bounds.width as i32,
                    self.bounds.height as i32,
                    false,
                );
                self.frames.lock().unwrap().push(frame);
                self.frametime = 0.0;
            }
        }

        //update input
        if !Core::has_scene() || !Core::scene().has_field() {
            let input = Core::input();
            if input.key_tap(self.open_key) && !self.is_saving() {
                if self.recording {
                    self.recording = false;
                    self.frames.lock().unwrap().clear();
                }
                self.open = !self.open;
            }

            let mut change = 0;
            if input.key_tap(self.speed_minus_key) {
                change -= 1;
            }
            if input.key_tap(self.speed_plus_key) {
                change += 1;
            }

            if change != 0 {
                let mut idx = 3;
                for (i, &mode) in self.speed_modes.iter().enumerate() {
                    if mode == self.speed_multiplier {
                        idx = i as i32;
                        break;
                    }
                }

                self.speed_multiplier = self.speed_modes[Mathf::clamp_int(idx + change, 0, self.speed_modes.len() as i32 - 1) as usize];
            }

            if input.key_tap(self.switch_mode_key) && !self.is_saving() {
                self.output_mp4 = !self.output_mp4;
            }

            if self.open {
                if input.key_down(self.resize_key) && !self.recording {
                    let xs = Mathf::round_step((wx + self.offsetx - input.mouse_x() as f32).abs(), 2.0);
                    let ys = Mathf::round_step((wy + self.offsety - input.mouse_y() as f32).abs(), 2.0);
                    self.bounds.set(-xs, -ys, xs * 2.0, ys * 2.0);
                }

                if input.key_down(self.shift_key) {
                    self.offsetx = Mathf::lerp_delta(self.offsetx, input.mouse_x() as f32 - wx, self.drift_speed);
                    self.offsety = Mathf::lerp_delta(self.offsety, input.mouse_y() as f32 - wy, self.drift_speed);
                }

                if input.key_tap(self.record_key) && !self.is_saving() {
                    if !self.recording {
                        self.frames.lock().unwrap().clear();
                        self.recording = true;
                    } else {
                        self.recording = false;
                        self.saving.store(true, Ordering::SeqCst);
                        self.saveprogress.store(0f32.to_bits(), Ordering::SeqCst);
                        self.start_saving();
                    }
                }
            }
        }

        //draw UI
        if self.open {
            let saved_proj = Draw::proj();
            Draw::proj_ortho(0.0, 0.0, Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);

            let input = Core::input();
            Draw::color_c(if input.key_down(self.resize_key) && !self.recording {
                &Color::green
            } else if input.key_down(self.shift_key) {
                &Color::orange
            } else if self.recording {
                &Color::red
            } else {
                &Color::yellow
            });

            Lines::stroke(2.0);
            Lines::rect(self.bounds.x + wx + self.offsetx, self.bounds.y + wy + self.offsety, self.bounds.width, self.bounds.height);

            let saving = self.is_saving();
            let saveprogress = self.save_progress();
            if saving {
                Draw::color_c(&Color::black);
                let w = 200.0;
                let h = 50.0;
                Fill::crect(wx - w / 2.0, wy - h / 2.0, w, h);
                Draw::color_lerp(&Color::red, &Color::green, saveprogress);
                Fill::crect(wx - w / 2.0, wy - h / 2.0, w * saveprogress, h);
            }

            //attempt fetching font from several sources
            let mut font: Option<std::rc::Rc<Font>> = None;

            if Core::has_assets() && Core::assets().contains_type("outline", AssetType::of::<Font>()) {
                font = Some(Core::assets().get_typed::<Font>("outline"));
            }

            if font.is_none() && Core::has_scene() && Core::scene().has_style::<LabelStyle>() {
                font = Core::scene().get_style::<LabelStyle>().font.clone();
            }

            if let Some(font) = font {
                let scl = font.get_data().scale_x;

                font.get_data().set_scale(1.0);
                let status = if saving {
                    format!("[sky][[saving {}%]", (saveprogress * 100.0) as i32)
                } else if self.recording {
                    "[scarlet][[recording]".to_string()
                } else if self.output_mp4 {
                    "[coral]mp4".to_string()
                } else {
                    "[royal]gif".to_string()
                };
                let mode = if !self.recording && !saving { format!(" [gray][[{}]", self.switch_mode_key.get_name()) } else { String::new() };
                let speed = if self.speed_multiplier == 1.0 {
                    String::new()
                } else {
                    format!("\n[white]speed: [royal]{}[gray]x", Strings::auto_fixed(self.speed_multiplier, 2))
                };
                font.draw_align(
                    &format!("{}x{} {status}{mode}{speed}", self.bounds.width as i32, self.bounds.height as i32),
                    self.bounds.x + wx + self.offsetx + self.bounds.width / 2.0,
                    self.bounds.y + wy + self.offsety - 4.0,
                    Align::center,
                );
                font.get_data().set_scale(scl);
            }

            Draw::color();
            Draw::flush();
            Draw::proj_set(&saved_proj);
        }
    }

    /// The `Threads.daemon` body that pipes the frames to ffmpeg.
    fn start_saving(&self) {
        let frames = self.frames.clone();
        let saving = self.saving.clone();
        let saveprogress = self.saveprogress.clone();
        let export_directory = self.export_directory.clone();
        let export_path = export_directory.absolute_path();
        let recordfps = self.recordfps;
        let (width, height) = (self.bounds.width as i32, self.bounds.height as i32);
        let output_mp4 = self.output_mp4;

        Threads::daemon(move || {
            let count = frames.lock().unwrap().len();
            if count == 0 {
                saving.store(false, Ordering::SeqCst);
                return;
            }

            let result = (|| -> std::io::Result<()> {
                std::fs::create_dir_all(&export_path)?;

                //pix_fmt yuv420p -profile:v baseline -level 3.0 -vcodec libx264 -crf 18 -
                let args = Strings::format(
                    "@ -r @ -s @x@ -f rawvideo -pix_fmt rgba -i - -frames:v @ -filter:v vflip@ @@/@.@",
                    &[
                        &(if OS::get().is_linux { "/usr/bin/ffmpeg" } else { "ffmpeg" }),
                        &recordfps,
                        &width,
                        &height,
                        &count,
                        &(if output_mp4 { "" } else { ",split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse" }),
                        &(if output_mp4 { "-c:v libx264 -pix_fmt yuv420p " } else { "" }),
                        &export_path,
                        &simple_date_format("yyyy-MM-dd-HH-mm-ss", current_time_millis()),
                        &(if output_mp4 { "mp4" } else { "gif" }),
                    ],
                );

                let parts = jregex::split(&args, " ");
                let mut process = Command::new(&parts[0]).args(&parts[1..]).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
                {
                    let mut out = process.stdin.take().unwrap();
                    let frames = frames.lock().unwrap();
                    for frame in frames.iter() {
                        out.write_all(frame)?;
                        out.flush()?;
                        let p = f32::from_bits(saveprogress.load(Ordering::SeqCst)) + 1.0 / frames.len() as f32;
                        saveprogress.store(p.to_bits(), Ordering::SeqCst);
                    }
                }
                process.wait()?;
                Ok(())
            })();
            if let Err(e) = result {
                Log::err_throwable(&Throwable::from_error(&e));
            }

            frames.lock().unwrap().clear();
            saving.store(false, Ordering::SeqCst);
        });
    }
}
