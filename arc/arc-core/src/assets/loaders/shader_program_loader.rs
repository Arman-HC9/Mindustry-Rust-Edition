// port of: Arc-160.8/arc-core/src/arc/assets/loaders/ShaderProgramLoader.java

//! `AssetLoader` for `Shader` instances loaded from text files. If the file suffix is ".vert", it is assumed to be a
//! vertex shader, and a fragment shader is found using the same file name with a ".frag" suffix. And vice versa if the file
//! suffix is ".frag". These default suffixes can be changed in the ShaderProgramLoader constructor.
//!
//! For all other file suffixes, the same file is used for both (and therefore should internally distinguish between the
//! programs using preprocessor directives and `ShaderProgram#prependVertexCode` and
//! `ShaderProgram#prependFragmentCode`).
//!
//! The above default behavior for finding the files can be overridden by explicitly setting the file names in a
//! `ShaderProgramParameter`. The parameter can also be used to prepend code to the programs.
//! @author cypherdare

use std::any::Any;
use std::rc::Rc;

use super::asset_loader::AssetLoader;
use super::asynchronous_asset_loader::AsynchronousAssetLoader;
use super::file_handle_resolver::FileHandleResolver;
use crate::assets::asset_descriptor::{Asset, AssetDescriptorRef, AssetRef};
use crate::assets::asset_loader_parameters::{AssetLoaderParameters, AssetParams, ParamsRef};
use crate::assets::asset_manager::AssetManager;
use crate::files::fi::Fi;
use crate::graphics::gl::shader::Shader;
use crate::struct_::seq::Seq;
use crate::util::log::Log;

impl Asset for Shader {
    const NAME: &'static str = "arc.graphics.gl.Shader";
    const SIMPLE_NAME: &'static str = "Shader";

    fn dispose_fn() -> Option<fn(&dyn Any)> {
        Some(|a| a.downcast_ref::<Shader>().unwrap().dispose())
    }
}

pub struct ShaderProgramParameter {
    pub base: AssetLoaderParameters,
    /// File name to be used for the vertex program instead of the default determined by the file name used to submit this asset
    /// to AssetManager.
    pub vertex_file: Option<String>,
    /// File name to be used for the fragment program instead of the default determined by the file name used to submit this
    /// asset to AssetManager.
    pub fragment_file: Option<String>,
    /// Whether to log (at the error level) the shader's log if it fails to compile. Default true.
    pub log_on_compile_failure: bool,
    /// Code that is always added to the vertex shader code. This is added as-is, and you should include a newline (`\n`) if
    /// needed.
    pub prepend_vertex_code: Option<String>,
    /// Code that is always added to the fragment shader code. This is added as-is, and you should include a newline (`\n`) if
    /// needed.
    pub prepend_fragment_code: Option<String>,
}

impl Default for ShaderProgramParameter {
    fn default() -> Self {
        ShaderProgramParameter {
            base: AssetLoaderParameters::new(),
            vertex_file: None,
            fragment_file: None,
            log_on_compile_failure: true,
            prepend_vertex_code: None,
            prepend_fragment_code: None,
        }
    }
}

impl AssetParams for ShaderProgramParameter {
    fn base(&self) -> &AssetLoaderParameters {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct ShaderProgramLoader {
    resolver: FileHandleResolver,
    vertex_file_suffix: String,
    fragment_file_suffix: String,
}

impl ShaderProgramLoader {
    pub fn new(resolver: FileHandleResolver) -> Self {
        Self::new_suffixes(resolver, ".vert", ".frag")
    }

    pub fn new_suffixes(resolver: FileHandleResolver, vertex_file_suffix: &str, fragment_file_suffix: &str) -> Self {
        ShaderProgramLoader { resolver, vertex_file_suffix: vertex_file_suffix.to_string(), fragment_file_suffix: fragment_file_suffix.to_string() }
    }
}

impl AssetLoader for ShaderProgramLoader {
    fn resolver(&self) -> &FileHandleResolver {
        &self.resolver
    }

    fn get_dependencies(&mut self, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) -> Option<Seq<AssetDescriptorRef>> {
        None
    }

    fn as_async(&mut self) -> Option<&mut dyn AsynchronousAssetLoader> {
        Some(self)
    }
}

impl AsynchronousAssetLoader for ShaderProgramLoader {
    fn load_async(&mut self, _manager: &mut AssetManager, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) {}

    fn load_sync(&mut self, _manager: &mut AssetManager, file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) -> AssetRef {
        let parameter = parameter.and_then(|p| p.as_any().downcast_ref::<ShaderProgramParameter>());
        let mut vert_file_name: Option<String> = None;
        let mut frag_file_name: Option<String> = None;
        if let Some(p) = parameter {
            if p.vertex_file.is_some() {
                vert_file_name = p.vertex_file.clone();
            }
            if p.fragment_file.is_some() {
                frag_file_name = p.fragment_file.clone();
            }
        }
        if vert_file_name.is_none() && file_name.ends_with(&self.fragment_file_suffix) {
            vert_file_name = Some(format!("{}{}", &file_name[..file_name.len() - self.fragment_file_suffix.len()], self.vertex_file_suffix));
        }
        if frag_file_name.is_none() && file_name.ends_with(&self.vertex_file_suffix) {
            frag_file_name = Some(format!("{}{}", &file_name[..file_name.len() - self.vertex_file_suffix.len()], self.fragment_file_suffix));
        }
        let vertex_file = match &vert_file_name {
            None => file.clone(),
            Some(n) => self.resolve(n),
        };
        let fragment_file = match &frag_file_name {
            None => file.clone(),
            Some(n) => self.resolve(n),
        };
        let mut vertex_code = vertex_file.read_string();
        let mut fragment_code = if vertex_file == fragment_file { vertex_code.clone() } else { fragment_file.read_string() };
        if let Some(p) = parameter {
            if let Some(pre) = &p.prepend_vertex_code {
                vertex_code = format!("{pre}{vertex_code}");
            }
            if let Some(pre) = &p.prepend_fragment_code {
                fragment_code = format!("{pre}{fragment_code}");
            }
        }

        let shader = Shader::new(&vertex_code, &fragment_code);
        if parameter.is_none_or(|p| p.log_on_compile_failure) && !shader.is_compiled() {
            Log::err(&format!("Shader {file_name} failed to compile:\n{}", shader.get_log()), &[]);
        }

        Rc::new(shader)
    }
}
