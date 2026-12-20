//! Smoke test: every filter is built from its real shader sources (`extensions/fx/assets`) and run through an
//! `FxProcessor` chain on the mock GL backend (no numeric output to compare: the filters only issue GL calls).
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use arc_core::core::Core;
use arc_core::mock::mock_files::MockFiles;
use arc_core::graphics::gl20::GL20;
use arc_core::rt::nio_typed::IntBuffer;
use arc_core::mock::mock_graphics::MockGraphics;
use arc_core::rt::jfile::add_classpath_root;
use arc_ext_fx::fx::filters::*;
use arc_ext_fx::fx::fx_filter::{FxFilter, FxFilterRef};
use arc_ext_fx::fx::fx_processor::FxProcessor;

/// The mock GL, except that shaders compile and link (`MockGL20` reports a failed compilation).
struct ShaderGL;

impl GL20 for ShaderGL {
    fn gl_create_shader(&mut self, _type: i32) -> i32 {
        1
    }

    fn gl_create_program(&mut self) -> i32 {
        1
    }

    fn gl_get_shaderiv(&mut self, _shader: i32, pname: i32, params: &IntBuffer) {
        // GL_COMPILE_STATUS
        if pname == 0x8B81 {
            params.duplicate().put_at(0, 1);
        }
    }

    fn gl_get_programiv(&mut self, _program: i32, pname: i32, params: &IntBuffer) {
        // GL_LINK_STATUS
        if pname == 0x8B82 {
            params.duplicate().put_at(0, 1);
        }
    }
}

fn rc<T: FxFilter + 'static>(f: T) -> FxFilterRef {
    Rc::new(RefCell::new(f))
}

#[test]
fn filters_run_in_processor_chain() {
    Core::set_gl(Box::new(ShaderGL));
    Core::set_graphics(Box::new(MockGraphics::new()));
    Core::set_files(Arc::new(MockFiles::new()));
    add_classpath_root(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Arc-160.8/extensions/fx/assets"));

    let mut fx = FxProcessor::new_size(64, 32);
    let filters = vec![
        rc(copy_filter::CopyFilter::new()),
        rc(fisheye_distortion_filter::FisheyeDistortionFilter::new()),
        rc(threshold_filter::ThresholdFilter::new()),
        rc(chromatic_aberration_filter::ChromaticAberrationFilter::new(12)),
        rc(radial_distortion_filter::RadialDistortionFilter::new()),
        rc(ripple_filter::RippleFilter::new(1.0, 2.0)),
        rc(noise_filter::NoiseFilter::new(0.3, 1.0)),
        rc(old_tv_filter::OldTvFilter::new()),
        rc(levels_filter::LevelsFilter::new()),
        rc(hdr_filter::HdrFilter::new()),
        rc(film_grain_filter::FilmGrainFilter::new()),
        rc(nfaa_filter::NfaaFilter::new()),
        rc(lens_flare_filter::LensFlareFilter::new()),
        rc(fxaa_filter::FxaaFilter::new()),
        rc(zoom_filter::ZoomFilter::new()),
        rc(crt_filter::CrtFilter::new()),
        rc(radial_blur_filter::RadialBlurFilter::new(4)),
        rc(vignetting_filter::VignettingFilter::new(true)),
        rc(motion_blur_filter::MotionBlurFilter::new(motion_blur_filter::BlurFunction::MIX)),
        rc(blur_filter::BlurFilter::new()),
        rc(bloom_filter::BloomFilter::new()),
    ];
    for f in &filters {
        fx.add_effect(f.clone());
    }
    fx.set_effect_priority(&filters[3], 5);
    filters[1].borrow_mut().set_disabled(true);
    assert!(fx.has_enabled_effects());

    for frame in 0..3 {
        fx.clear();
        assert!(fx.begin());
        assert!(!fx.begin());
        assert!(fx.end());
        fx.apply_effects();
        fx.render();
        assert!(fx.has_result(), "frame {frame}");
    }
    fx.resize(128, 64);
    fx.rebind();
    fx.remove_effect(&filters[0]);
    fx.apply_effects();

    // A Convolve2d shares the horizontal weights with the vertical filter.
    let c = convolve2d_filter::Convolve2dFilter::new(2);
    assert!(Rc::ptr_eq(c.hor.weights.as_ref().unwrap(), c.vert.weights.as_ref().unwrap()));
    assert_eq!(c.offsets_hor.borrow().len(), 10);

    for f in &filters {
        f.borrow_mut().dispose();
    }
    fx.dispose();
}
