use crate::platform::{Current, PluginFrames};

impl PluginFrames for Current {
    fn frames_held_apart(&self) -> bool {
        true
    }

    // WebView2 serves a registered scheme behind `http://<scheme>.localhost`.
    fn scheme_origin(&self, scheme: &str) -> String {
        format!("http://{scheme}.localhost")
    }
}
