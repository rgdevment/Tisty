/// Keeping a plugin's frame away from the window's IPC, so plugins may load at all.
pub trait PluginFrames {
    /// Whether a sandboxed frame is proved to reach no command here. Asked before the first window: what keeps it so may
    /// have to be put in place, and where that fails the answer is `false` and no plugin loads.
    fn frames_held_apart(&self) -> bool;
    /// Whether nothing a frame asks for reaches an address, its hints to connect ahead included. Where they do, only
    /// Tisty's own plugins may open, which ask for none.
    fn frames_kept_off_the_network(&self) -> bool;
    /// Whether the window's own rule on where it may go is asked about the frames inside it too, Tisty's among them.
    fn frames_ask_the_window(&self) -> bool;
    /// Where the engine serves a scheme Tauri registers: a plugin's policy names its own whole.
    fn scheme_origin(&self, scheme: &str) -> String;
    /// The same scheme served at an address nothing else shares, so what loads there hangs alone; where the engine has no
    /// such thing, the one address there is.
    fn scheme_origin_at(&self, scheme: &str, place: &str) -> String;
    /// Whether a frame runs on the window's own thread, so that one that never yields stops the whole window.
    fn frames_hold_the_window(&self) -> bool;
    /// Keeps a frame opened at the scheme on its first page: from there it goes nowhere, not even to Tisty's own pages.
    /// A window where this fails is served no plugin at all, and `lost` says so of one where it fails later.
    fn frames_stay(
        &self,
        webview: &tauri::webview::PlatformWebview,
        scheme: &str,
        lost: Box<dyn Fn()>,
    ) -> Result<(), String>;
    /// Says that the process of a frame ended as soon as the engine knows, with the addresses it names of those opened at
    /// the scheme. With none, a process of some page is gone and nobody says whose, which a page that closed leaves too.
    /// Where a frame runs on the window's own thread there is nothing to say: the window ends with it.
    fn frames_fall(
        &self,
        _: &tauri::webview::PlatformWebview,
        _: &str,
        _: Box<dyn Fn(Vec<String>)>,
    ) -> Result<(), String> {
        Ok(())
    }
}
