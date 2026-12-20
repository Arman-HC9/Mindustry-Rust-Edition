// port of: Arc-160.8/arc-core/src/arc/graphics/GLTexture.java

//! Class representing an OpenGL texture by its target and handle. Keeps track of its state like the TextureFilter and
//! TextureWrap. Also provides some (protected) static methods to create TextureData and upload image data.
//!
//! Port notes: textures are shared (`Rc<Texture>`), so the mutable state is in `Cell`s and every method takes
//! `&self`. The abstract class is the struct `GLTexture` plus the trait `GLTextureImpl` (for `getDepth`).

use std::cell::Cell;

use crate::graphics::gl20::*;
use crate::graphics::gl_class::Gl;
use crate::graphics::texture::{TextureFilter, TextureWrap};
use crate::graphics::texture_data::TextureData;
use crate::rt::nio_typed::Buffer;

#[derive(Debug)]
pub struct GLTexture {
    /// The target of this texture, used when binding the texture, e.g. GL_TEXTURE_2D
    pub gl_target: i32,
    pub width: Cell<i32>,
    pub height: Cell<i32>,
    pub(crate) gl_handle: Cell<i32>,
    pub(crate) min_filter: Cell<TextureFilter>,
    pub(crate) mag_filter: Cell<TextureFilter>,
    pub(crate) u_wrap: Cell<TextureWrap>,
    pub(crate) v_wrap: Cell<TextureWrap>,
}

/// The abstract part of `GLTexture` (implemented by Texture, Cubemap, TextureArray).
pub trait GLTextureImpl {
    fn gl_texture(&self) -> &GLTexture;

    /// @return the depth of the texture in pixels
    fn get_depth(&self) -> i32;
}

impl GLTexture {
    /// Generates a new OpenGL texture with the specified target.
    pub fn new(gl_target: i32) -> Self {
        Self::with_handle(gl_target, Gl::gen_texture())
    }

    pub fn with_handle(gl_target: i32, gl_handle: i32) -> Self {
        GLTexture {
            gl_target,
            width: Cell::new(0),
            height: Cell::new(0),
            gl_handle: Cell::new(gl_handle),
            min_filter: Cell::new(TextureFilter::nearest),
            mag_filter: Cell::new(TextureFilter::nearest),
            u_wrap: Cell::new(TextureWrap::clampToEdge),
            v_wrap: Cell::new(TextureWrap::clampToEdge),
        }
    }

    /// `uploadImageData(int target, TextureData data)`
    pub(crate) fn upload_image_data(target: i32, data: Option<&mut dyn TextureData>) {
        Self::upload_image_data_level(target, data, 0);
    }

    /// `uploadImageData(int target, TextureData data, int miplevel)`
    pub fn upload_image_data_level(target: i32, data: Option<&mut dyn TextureData>, miplevel: i32) {
        let Some(data) = data else {
            return;
        };

        if !data.is_prepared() {
            data.prepare();
        }

        if data.is_custom() {
            data.consume_custom_data(target);
            return;
        }

        let mut pixmap = data.consume_pixmap().expect("NullPointerException: TextureData returned no pixmap");
        let dispose_pixmap = data.dispose_pixmap();

        //note that pixmap data is always 4-byte aligned, no padding between rows; GL_UNPACK_ALIGNMENT is unnecessary
        if data.use_mip_maps() {
            Gl::tex_image2d(target, 0, pixmap.get_gl_internal_format(), pixmap.width, pixmap.height, 0, pixmap.get_gl_format(), pixmap.get_gl_type(), Some(&pixmap.pixels as &dyn Buffer));
            Gl::generate_mipmap(target);
        } else {
            Gl::tex_image2d(target, miplevel, pixmap.get_gl_internal_format(), pixmap.width, pixmap.height, 0, pixmap.get_gl_format(), pixmap.get_gl_type(), Some(&pixmap.pixels as &dyn Buffer));
        }

        if dispose_pixmap {
            pixmap.dispose();
        }
    }

    pub fn width(&self) -> i32 {
        self.width.get()
    }

    pub fn height(&self) -> i32 {
        self.height.get()
    }

    /// Binds this texture. The texture will be bound to the currently active texture unit.
    pub fn bind(&self) {
        Gl::bind_texture(self.gl_target, self.gl_handle.get());
    }

    /// Binds the texture to the given texture unit. Sets the currently active texture unit.
    pub fn bind_unit(&self, unit: i32) {
        Gl::active_texture(Gl::texture0 + unit);
        Gl::bind_texture(self.gl_target, self.gl_handle.get());
    }

    /// @return The `TextureFilter` used for minification.
    pub fn get_min_filter(&self) -> TextureFilter {
        self.min_filter.get()
    }

    /// @return The `TextureFilter` used for magnification.
    pub fn get_mag_filter(&self) -> TextureFilter {
        self.mag_filter.get()
    }

    /// @return The `TextureWrap` used for horizontal (U) texture coordinates.
    pub fn get_u_wrap(&self) -> TextureWrap {
        self.u_wrap.get()
    }

    /// @return The `TextureWrap` used for vertical (V) texture coordinates.
    pub fn get_v_wrap(&self) -> TextureWrap {
        self.v_wrap.get()
    }

    /// @return The OpenGL handle for this texture.
    pub fn get_texture_object_handle(&self) -> i32 {
        self.gl_handle.get()
    }

    /// Sets the `TextureWrap` for this texture on the u and v axis. Assumes the texture is bound and active!
    pub fn unsafe_set_wrap(&self, u: Option<TextureWrap>, v: Option<TextureWrap>) {
        self.unsafe_set_wrap_force(u, v, false);
    }

    /// Sets the `TextureWrap` for this texture on the u and v axis. Assumes the texture is bound and active!
    /// @param force True to always set the values, even if they are the same as the current values.
    pub fn unsafe_set_wrap_force(&self, u: Option<TextureWrap>, v: Option<TextureWrap>, force: bool) {
        if let Some(u) = u {
            if force || self.u_wrap.get() != u {
                Gl::tex_parameteri(self.gl_target, GL_TEXTURE_WRAP_S, u.get_gl_enum());
                self.u_wrap.set(u);
            }
        }
        if let Some(v) = v {
            if force || self.v_wrap.get() != v {
                Gl::tex_parameteri(self.gl_target, GL_TEXTURE_WRAP_T, v.get_gl_enum());
                self.v_wrap.set(v);
            }
        }
    }

    /// `setWrap(TextureWrap wrap)`
    pub fn set_wrap(&self, wrap: TextureWrap) {
        self.set_wrap_uv(wrap, wrap);
    }

    /// Sets the `TextureWrap` for this texture on the u and v axis. This will bind this texture!
    pub fn set_wrap_uv(&self, u: TextureWrap, v: TextureWrap) {
        self.u_wrap.set(u);
        self.v_wrap.set(v);
        self.bind();
        Gl::tex_parameteri(self.gl_target, GL_TEXTURE_WRAP_S, u.get_gl_enum());
        Gl::tex_parameteri(self.gl_target, GL_TEXTURE_WRAP_T, v.get_gl_enum());
    }

    /// Sets the `TextureFilter` for this texture for minification and magnification. Assumes the texture is bound and active!
    pub fn unsafe_set_filter(&self, min_filter: Option<TextureFilter>, mag_filter: Option<TextureFilter>) {
        self.unsafe_set_filter_force(min_filter, mag_filter, false);
    }

    /// Sets the `TextureFilter` for this texture for minification and magnification. Assumes the texture is bound and active!
    /// @param force True to always set the values, even if they are the same as the current values.
    pub fn unsafe_set_filter_force(&self, min_filter: Option<TextureFilter>, mag_filter: Option<TextureFilter>, force: bool) {
        if let Some(min_filter) = min_filter {
            if force || self.min_filter.get() != min_filter {
                Gl::tex_parameteri(self.gl_target, GL_TEXTURE_MIN_FILTER, min_filter.gl_enum());
                self.min_filter.set(min_filter);
            }
        }
        if let Some(mag_filter) = mag_filter {
            if force || self.mag_filter.get() != mag_filter {
                Gl::tex_parameteri(self.gl_target, GL_TEXTURE_MAG_FILTER, mag_filter.gl_enum());
                self.mag_filter.set(mag_filter);
            }
        }
    }

    /// `setFilter(TextureFilter filter)`
    pub fn set_filter(&self, filter: TextureFilter) {
        self.set_filter_min_mag(filter, filter);
    }

    /// Sets the `TextureFilter` for this texture for minification and magnification. This will bind this texture!
    pub fn set_filter_min_mag(&self, min_filter: TextureFilter, mag_filter: TextureFilter) {
        self.min_filter.set(min_filter);
        self.mag_filter.set(mag_filter);
        self.bind();
        Gl::tex_parameteri(self.gl_target, GL_TEXTURE_MIN_FILTER, min_filter.gl_enum());
        Gl::tex_parameteri(self.gl_target, GL_TEXTURE_MAG_FILTER, mag_filter.gl_enum());
    }

    /// Destroys the OpenGL Texture as specified by the glHandle.
    pub fn dispose(&self) {
        if self.gl_handle.get() != 0 {
            Gl::delete_texture(self.gl_handle.get());
            self.gl_handle.set(0);
        }
    }

    /// Java: `isDisposed()` of `Disposable` (false by default; `Texture` overrides it).
    pub fn is_disposed(&self) -> bool {
        false
    }
}
