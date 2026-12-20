// port of: Mindustry-160.8/core/src/mindustry/net/ServerGroup.java

use arc_core::core::Core;

/// `ServerGroup`: a group of community server addresses (a name and its hosts).
#[derive(Clone, Debug, Default)]
pub struct ServerGroup {
    pub name: String,
    pub addresses: Vec<String>,
    pub prioritized: bool,
}

impl ServerGroup {
    /// `ServerGroup(String name, String[] addresses, boolean prioritized)`
    pub fn new_prioritized(name: &str, addresses: Vec<String>, prioritized: bool) -> ServerGroup {
        ServerGroup { name: name.to_string(), addresses, prioritized }
    }

    /// `ServerGroup(String name, String[] addresses)`
    pub fn new(name: &str, addresses: Vec<String>) -> ServerGroup {
        Self::new_prioritized(name, addresses, false)
    }

    /// `hidden()`
    pub fn hidden(&self) -> bool {
        Core::settings().get_bool_or(&format!("{}-hidden", self.key()), false)
    }

    /// `favorite()`
    pub fn favorite(&self) -> bool {
        Core::settings().get_bool_or(&format!("{}-favorite", self.key()), false)
    }

    /// `setHidden(boolean hidden)`
    pub fn set_hidden(&self, hidden: bool) {
        Core::settings().put(&format!("{}-hidden", self.key()), hidden);
    }

    /// `setFavorite(boolean favorite)`
    pub fn set_favorite(&self, favorite: bool) {
        Core::settings().put(&format!("{}-favorite", self.key()), favorite);
    }

    /// `key()`
    fn key(&self) -> String {
        format!(
            "server-{}",
            if self.name.is_empty() {
                if self.addresses.is_empty() { String::new() } else { self.addresses[0].clone() }
            } else {
                self.name.clone()
            }
        )
    }
}
