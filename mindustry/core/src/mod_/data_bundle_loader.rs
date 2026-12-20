// port of: Mindustry-160.8/core/src/mindustry/mod/DataBundleLoader.java

use arc_core::core::Core;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::util::io::properties_utils::PropertiesUtils;
use arc_core::util::log::Log;

use crate::mod_::data::bundle_asset::BundleAsset;
use crate::mod_::data::data_asset::DataAssetRef;

/// `DataBundleLoader`
#[derive(Default)]
pub struct DataBundleLoader {
    /// the bundles that were modified, with their properties before the data bundles were merged in
    original_properties: Vec<(arc_core::util::i18_n_bundle::I18NBundle, ObjectMap<String, String>)>,
}

impl DataBundleLoader {
    pub fn new() -> DataBundleLoader {
        DataBundleLoader::default()
    }

    /// `load(Seq<BundleAsset> assets)`
    pub fn load(&mut self, assets: &[DataAssetRef]) {
        if assets.is_empty() {
            return;
        }

        let mut locale_to_bundles: Vec<(String, Vec<DataAssetRef>)> = Vec::new();
        for asset in assets {
            let (has_file, name) = {
                let a = asset.borrow();
                (a.base().get_cache_file().is_some(), a.base().name.clone())
            };
            if !has_file {
                continue;
            }
            match locale_to_bundles.iter_mut().find(|(n, _)| *n == name) {
                Some((_, list)) => list.push(asset.clone()),
                None => locale_to_bundles.push((name, vec![asset.clone()])),
            }
        }

        //add new keys to each bundle
        let mut bundle = Some(Core::bundle());
        while let Some(b) = bundle {
            let locale_name = b.get_locale().to_string();
            let target_file_name = format!("bundle{}", if locale_name.is_empty() { String::new() } else { format!("_{locale_name}") });

            if let Some((_, replacements)) = locale_to_bundles.iter().find(|(n, _)| *n == target_file_name) {
                self.original_properties.push((b.clone(), b.get_properties().copy()));

                for asset in replacements {
                    let text = asset.borrow().base().get_cache_file_no_null().read_string();
                    if let Err(e) = arc_core::rt::throwable::try_catch(|| b.with_properties(|p| PropertiesUtils::load(p, &text))) {
                        Log::err("Error loading bundles @", &[&e.get_message().unwrap_or("null")]);
                    }
                }
            }

            bundle = b.get_parent();
        }
    }

    /// `unload()`
    pub fn unload(&mut self) {
        for (bundle, properties) in self.original_properties.drain(..) {
            bundle.with_properties(|p| *p = properties.copy());
        }
    }
}

#[allow(dead_code)]
fn _unused(_: &BundleAsset) {}
