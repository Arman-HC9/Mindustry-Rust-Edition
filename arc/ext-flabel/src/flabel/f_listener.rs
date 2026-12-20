// port of: Arc-160.8/extensions/flabel/src/arc/flabel/FListener.java

/// Simple listener for fancy label events.
pub trait FListener {
    /// Called each time an `EVENT` token is processed.
    ///
    /// @param event Name of the event specified in the token. e.g. `{EVENT=player_name}` will have `player_name` as
    /// argument.
    fn event(&self, _event: &str) {}

    /// Called when the char progression reaches the end.
    fn end(&self) {}

    /// Called when variable tokens are replaced in text. This is an alternative method to deal with variables, other than
    /// directly assigning replacement values to the label. Replacements returned by this method have priority over direct
    /// values, unless `null` is returned.
    ///
    /// @param variable The variable name assigned to the `{VAR}` token. For example, in `{VAR=townName}`, the variable will
    /// be `townName`
    /// @return The replacement String, or `null` if this method should be ignored and the regular values should be used
    /// instead.
    fn replace_variable(&self, variable: &str) -> Option<String> {
        Some(variable.to_string())
    }

    /// Called when a new character is displayed. May be called many times per frame depending on the label configurations
    /// and text speed. Useful to do a certain action each time a character is displayed, like playing a sound effect.
    fn on_char(&self, _ch: u16) {}
}
