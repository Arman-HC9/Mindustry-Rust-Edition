// port of: Mindustry-160.8/core/src/mindustry/mod/Mod.java

use std::any::Any;

use arc_core::files::fi::Fi;
use arc_core::util::command_handler::CommandHandler;

use crate::graphics::multi_packer::MultiPacker;
use crate::vars::Vars;

/// A mod's main class (`Mod`): the callbacks of the Java base class are trait methods with empty defaults.
/// (Only built-in implementations can exist: JAR mods are not supported.)
pub trait Mod: Any {
    fn as_any(&self) -> &dyn Any;

    /// @return the folder where configuration files for this mod should go.
    /// `getConfigFolder()`
    fn get_config_folder(&self) -> Fi
    where
        Self: Sized,
    {
        Vars::mods().get_config_folder(self)
    }

    /// @return the config file for this plugin, as the file 'mods/[plugin-name]/config.json'.
    /// `getConfig()`
    fn get_config(&self) -> Fi
    where
        Self: Sized,
    {
        Vars::mods().get_config(self)
    }

    /// Called after all plugins have been created and commands have been registered.
    /// `init()`
    fn init(&self) {}

    /// Called on clientside mods. Load content here.
    /// `loadContent()`
    fn load_content(&self) {}

    /// Called during sprite packing to allow adding custom textures
    /// `packSprites(MultiPacker packer)`
    fn pack_sprites(&self, _packer: &MultiPacker) {}

    /// Register any commands to be used on the server side, e.g. from the console.
    /// `registerServerCommands(CommandHandler handler)`
    fn register_server_commands(&self, _handler: &mut CommandHandler<()>) {}

    /// Register any commands to be used on the client side, e.g. sent from an in-game player.
    /// `registerClientCommands(CommandHandler handler)`
    fn register_client_commands(&self, _handler: &mut CommandHandler<std::rc::Rc<dyn crate::gen_::Playerc>>) {}

    /// `this instanceof Plugin`
    fn is_plugin(&self) -> bool {
        false
    }
}
