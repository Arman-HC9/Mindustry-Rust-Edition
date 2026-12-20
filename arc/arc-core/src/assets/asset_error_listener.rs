// port of: Arc-160.8/arc-core/src/arc/assets/AssetErrorListener.java

use super::asset_descriptor::AssetDescriptorRef;
use crate::rt::throwable::Throwable;

pub trait AssetErrorListener {
    fn error(&self, asset: &AssetDescriptorRef, throwable: &Throwable);
}

impl<F: Fn(&AssetDescriptorRef, &Throwable)> AssetErrorListener for F {
    fn error(&self, asset: &AssetDescriptorRef, throwable: &Throwable) {
        self(asset, throwable)
    }
}
