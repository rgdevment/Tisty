use tauri::{AppHandle, Runtime, WebviewWindow};

/// The system's own translucent backing behind a window. `lay` and `lift` are called on the main thread.
pub trait Material {
    /// Whether this system has a material Tisty lays; where it has none, the choice is not offered.
    fn offers(&self) -> bool;
    /// `false` once the person asked the system for less transparency or more contrast.
    fn welcome(&self) -> bool;
    /// An answer of `Ok` is the only proof the window has something behind it.
    fn lay<R: Runtime>(&self, window: &WebviewWindow<R>) -> Result<(), String>;
    fn lift<R: Runtime>(&self, window: &WebviewWindow<R>);
    /// Settles the windows again whenever what `welcome` reads may have changed.
    fn follow_welcome<R: Runtime>(&self, app: AppHandle<R>);
}
