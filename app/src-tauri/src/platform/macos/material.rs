use std::ptr::NonNull;

use block2::RcBlock;
use objc2_app_kit::{NSWorkspace, NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification};
use objc2_foundation::NSNotification;
use tauri::{AppHandle, Runtime, WebviewWindow};
use window_vibrancy::{NSVisualEffectMaterial, NSVisualEffectState};

use crate::platform::{Current, Material};

// Off until somebody has seen it on a real window: the veil in material.css is still a whole one.
const SEEN: bool = false;

// The corner `#root` is cut to in index.css.
const CORNER: f64 = 10.0;

impl Material for Current {
    fn offers(&self) -> bool {
        SEEN
    }

    fn welcome(&self) -> bool {
        let workspace = NSWorkspace::sharedWorkspace();
        !workspace.accessibilityDisplayShouldReduceTransparency()
            && !workspace.accessibilityDisplayShouldIncreaseContrast()
    }

    fn lay<R: Runtime>(&self, window: &WebviewWindow<R>) -> Result<(), String> {
        // Every call adds a view of its own, so the one before goes first.
        self.lift(window);
        window_vibrancy::apply_vibrancy(
            window,
            NSVisualEffectMaterial::Sidebar,
            Some(NSVisualEffectState::FollowsWindowActiveState),
            Some(CORNER),
        )
        .map_err(|why| why.to_string())
    }

    fn lift<R: Runtime>(&self, window: &WebviewWindow<R>) {
        let _ = window_vibrancy::clear_vibrancy(window);
    }

    #[allow(unsafe_code)]
    fn follow_welcome<R: Runtime>(&self, app: AppHandle<R>) {
        let told = RcBlock::new(move |_: NonNull<NSNotification>| crate::material::settle(&app));
        // SAFETY: the block owns all it captures, an app handle may be used from any thread, and the centre keeps the block for the life of the app.
        let kept = unsafe {
            NSWorkspace::sharedWorkspace()
                .notificationCenter()
                .addObserverForName_object_queue_usingBlock(
                    Some(NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification),
                    None,
                    None,
                    &told,
                )
        };
        std::mem::forget(kept);
    }
}
