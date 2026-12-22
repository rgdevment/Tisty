use tauri::AppHandle;

use crate::booking::{Book, MARK};
use crate::platform::{Current, Notices};
#[cfg(tisty_flag = "plugins")]
use crate::platform::{Notice, Shows};

impl Notices for Current {
    const MOST: usize = 64;
    const PAGE: Option<&'static str> =
        Some("x-apple.systempreferences:com.apple.Notifications-Settings.extension");
    const SOUNDS: bool = false;

    fn urgent(&self) -> bool {
        center::urgent()
    }

    fn book(&self) -> Option<Box<dyn Book>> {
        center::book()
    }

    fn listen(&self, app: &AppHandle) {
        center::listen(app);
    }

    #[cfg(tisty_flag = "plugins")]
    fn shows(&self) -> Shows {
        center::shows()
    }

    #[cfg(tisty_flag = "plugins")]
    fn ask(&self) {
        center::asked();
    }

    #[cfg(tisty_flag = "plugins")]
    fn show(&self, notice: &Notice) -> bool {
        center::show(notice)
    }

    #[cfg(tisty_flag = "plugins")]
    fn withdraw(&self, plugins: &[String]) {
        center::withdraw(plugins);
    }
}

#[cfg(tisty_flag = "plugins")]
const OF_A_PLUGIN: &str = "plugin-";

fn pressed(app: &AppHandle, key: &str) {
    #[cfg(tisty_flag = "plugins")]
    if let Some(plugin) = key.strip_prefix(OF_A_PLUGIN) {
        return crate::plugin_bridge::notice_pressed(app, plugin);
    }
    if let Some(task) = task_of(key) {
        crate::viewing::to_task(app, task.to_string());
    }
}

fn task_of(key: &str) -> Option<&str> {
    let (_, task) = key.strip_prefix(MARK)?.split_once('-')?;
    (!task.is_empty()).then_some(task)
}

#[allow(unsafe_code)]
mod center {
    use crate::booking::{Book, Ring};
    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::{Bool, NSObject, NSObjectProtocol, ProtocolObject};
    use objc2::{AllocAnyThread, DefinedClass, define_class, msg_send};
    use objc2_foundation::{NSArray, NSDateComponents, NSError, NSString};
    use objc2_user_notifications::{
        UNAuthorizationOptions, UNAuthorizationStatus, UNCalendarNotificationTrigger,
        UNMutableNotificationContent, UNNotification, UNNotificationInterruptionLevel,
        UNNotificationPresentationOptions, UNNotificationRequest, UNNotificationResponse,
        UNNotificationSettings, UNNotificationSound, UNNotificationTrigger,
        UNUserNotificationCenter, UNUserNotificationCenterDelegate,
    };
    use std::ptr::NonNull;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::time::Duration;

    const WAIT: Duration = Duration::from_secs(2);

    // A copy signed to let reminders through carries the profile that grants it; without it macOS refuses the mark.
    pub fn urgent() -> bool {
        std::env::current_exe()
            .ok()
            .and_then(|exe| crate::platform::system::autostart::bundle_of(&exe))
            .is_some_and(|bundle| provisioned(&bundle))
    }

    pub fn provisioned(bundle: &std::path::Path) -> bool {
        bundle
            .join("Contents")
            .join("embedded.provisionprofile")
            .is_file()
    }

    // Outside a bundle the centre throws instead of answering.
    pub fn book() -> Option<Box<dyn Book>> {
        let exe = std::env::current_exe().ok()?;
        crate::platform::system::autostart::bundle_of(&exe)?;
        Some(Box::new(Center {
            asked: AtomicBool::new(false),
        }))
    }

    fn center() -> Retained<UNUserNotificationCenter> {
        UNUserNotificationCenter::currentNotificationCenter()
    }

    struct Center {
        asked: AtomicBool,
    }

    fn standing() -> Option<UNAuthorizationStatus> {
        let (told, heard) = mpsc::channel();
        let answer = RcBlock::new(move |settings: NonNull<UNNotificationSettings>| {
            let settings = unsafe { settings.as_ref() };
            let _ = told.send(settings.authorizationStatus());
        });
        center().getNotificationSettingsWithCompletionHandler(&answer);
        heard.recv_timeout(WAIT).ok()
    }

    fn granted(status: UNAuthorizationStatus) -> bool {
        status == UNAuthorizationStatus::Authorized || status == UNAuthorizationStatus::Provisional
    }

    #[cfg(tisty_flag = "plugins")]
    pub fn shows() -> crate::platform::Shows {
        use crate::platform::Shows;
        if book().is_none() {
            return Shows::Off;
        }
        match standing() {
            Some(status) if granted(status) => Shows::Yes,
            Some(status) if status == UNAuthorizationStatus::NotDetermined => Shows::Unasked,
            _ => Shows::Off,
        }
    }

    #[cfg(tisty_flag = "plugins")]
    pub fn asked() {
        if book().is_some() {
            ask();
        }
    }

    #[cfg(tisty_flag = "plugins")]
    pub fn show(notice: &crate::platform::Notice) -> bool {
        if book().is_none() {
            return false;
        }
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(&notice.heading));
        content.setBody(&NSString::from_str(&notice.text));
        added(
            &format!("{}{}", super::OF_A_PLUGIN, notice.plugin),
            &content,
            None,
        )
    }

    #[cfg(tisty_flag = "plugins")]
    pub fn withdraw(plugins: &[String]) {
        if book().is_none() {
            return;
        }
        let keys: Vec<Retained<NSString>> = plugins
            .iter()
            .map(|one| NSString::from_str(&format!("{}{one}", super::OF_A_PLUGIN)))
            .collect();
        center().removeDeliveredNotificationsWithIdentifiers(&NSArray::from_retained_slice(&keys));
    }

    fn added(
        key: &str,
        content: &UNMutableNotificationContent,
        trigger: Option<&UNNotificationTrigger>,
    ) -> bool {
        let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
            &NSString::from_str(key),
            content,
            trigger,
        );
        let (told, heard) = mpsc::channel();
        let answer = RcBlock::new(move |trouble: *mut NSError| {
            let _ = told.send(trouble.is_null());
        });
        center().addNotificationRequest_withCompletionHandler(&request, Some(&answer));
        heard.recv_timeout(WAIT).unwrap_or(false)
    }

    impl Book for Center {
        fn shows(&self) -> bool {
            match standing() {
                Some(status) if status == UNAuthorizationStatus::NotDetermined => {
                    if !self.asked.swap(true, Ordering::Relaxed) {
                        ask();
                    }
                    false
                }
                Some(status) => granted(status),
                None => false,
            }
        }

        fn pending(&self) -> Option<Vec<String>> {
            let (told, heard) = mpsc::channel();
            let answer = RcBlock::new(move |all: NonNull<NSArray<UNNotificationRequest>>| {
                let all = unsafe { all.as_ref() };
                let keys: Vec<String> =
                    all.iter().map(|one| one.identifier().to_string()).collect();
                let _ = told.send(keys);
            });
            center().getPendingNotificationRequestsWithCompletionHandler(&answer);
            heard.recv_timeout(WAIT).ok()
        }

        fn cancel(&self, keys: &[String]) {
            let keys: Vec<Retained<NSString>> =
                keys.iter().map(|one| NSString::from_str(one)).collect();
            center().removePendingNotificationRequestsWithIdentifiers(
                &NSArray::from_retained_slice(&keys),
            );
        }

        fn add(&self, ring: &Ring) -> bool {
            let content = UNMutableNotificationContent::new();
            content.setTitle(&NSString::from_str(&ring.heading));
            content.setBody(&NSString::from_str(&ring.title));
            if ring.heard {
                content.setSound(Some(&UNNotificationSound::defaultSound()));
            }
            if ring.urgent {
                content.setInterruptionLevel(UNNotificationInterruptionLevel::TimeSensitive);
            }
            let trigger = UNCalendarNotificationTrigger::triggerWithDateMatchingComponents_repeats(
                &parts(ring.at),
                false,
            );
            let trigger: &UNNotificationTrigger = &trigger;
            added(&ring.key(), &content, Some(trigger))
        }
    }

    fn parts(at: jiff::Timestamp) -> Retained<NSDateComponents> {
        let civil = at
            .to_zoned_datetime(jiff::tz::TimeZone::system())
            .datetime();
        let parts = NSDateComponents::new();
        parts.setYear(civil.year().into());
        parts.setMonth(civil.month().into());
        parts.setDay(civil.day().into());
        parts.setHour(civil.hour().into());
        parts.setMinute(civil.minute().into());
        parts.setSecond(civil.second().into());
        parts
    }

    fn ask() {
        let answer = RcBlock::new(|_granted: Bool, _trouble: *mut NSError| {});
        center().requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
            &answer,
        );
    }

    type Opened = Box<dyn Fn(String) + Send + Sync>;

    define_class!(
        #[unsafe(super(NSObject))]
        #[name = "TistyReminderListener"]
        #[ivars = Opened]
        struct Listener;

        unsafe impl NSObjectProtocol for Listener {}

        unsafe impl UNUserNotificationCenterDelegate for Listener {
            #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
            fn shown(
                &self,
                _center: &UNUserNotificationCenter,
                _notification: &UNNotification,
                show: &block2::DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
            ) {
                show.call((UNNotificationPresentationOptions::Banner
                    | UNNotificationPresentationOptions::List
                    | UNNotificationPresentationOptions::Sound,));
            }

            #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
            fn pressed(
                &self,
                _center: &UNUserNotificationCenter,
                response: &UNNotificationResponse,
                done: &block2::DynBlock<dyn Fn()>,
            ) {
                let key = response.notification().request().identifier().to_string();
                (self.ivars())(key);
                done.call(());
            }
        }
    );

    impl Listener {
        fn new(opened: Opened) -> Retained<Self> {
            let this = Self::alloc().set_ivars(opened);
            unsafe { msg_send![super(this), init] }
        }
    }

    // The centre holds its delegate weakly, and this one answers for as long as Tisty runs.
    pub fn listen(app: &tauri::AppHandle) {
        let app = app.clone();
        let listener = Listener::new(Box::new(move |key| super::pressed(&app, &key)));
        center().setDelegate(Some(ProtocolObject::from_ref(&*listener)));
        std::mem::forget(listener);
    }
}

#[cfg(test)]
#[path = "notices_test.rs"]
mod tests;
