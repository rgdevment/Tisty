use tauri::AppHandle;
use tisty_core::witness::{self, Fact, channel};
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::DateTime;
use windows::UI::Notifications::{
    NotificationSetting, ScheduledToastNotification, ToastNotificationManager, ToastNotifier,
};
use windows::core::HSTRING;

use crate::booking::{Book, Ring};
use crate::platform::{Current, Notices};
#[cfg(tisty_flag = "plugins")]
use crate::platform::{Notice, Shows};

impl Notices for Current {
    const MOST: usize = 256;
    const PAGE: Option<&'static str> = Some("ms-settings:notifications");
    const SOUNDS: bool = true;

    fn urgent(&self) -> bool {
        build().is_some_and(urgent_on)
    }

    fn book(&self) -> Option<Box<dyn Book>> {
        joined();
        Some(Box::new(Toasts::here()))
    }

    fn listen(&self, _app: &AppHandle) {}

    #[cfg(tisty_flag = "plugins")]
    fn shows(&self) -> Shows {
        joined();
        let setting = Toasts::here().notifier().and_then(|one| one.Setting());
        plugins::shows(setting.ok())
    }

    #[cfg(tisty_flag = "plugins")]
    fn ask(&self) {}

    #[cfg(tisty_flag = "plugins")]
    fn show(&self, notice: &Notice) -> bool {
        joined();
        plugins::shown(notice)
            .inspect_err(|why| {
                witness::warn(
                    channel::HERALD,
                    "Windows would not show a plugin's notice",
                    &[("why", Fact::Why(why.message()))],
                );
            })
            .is_ok()
    }

    #[cfg(tisty_flag = "plugins")]
    fn withdraw(&self, _plugins: &[String]) {
        joined();
        let _ = plugins::withdrawn();
    }
}

#[cfg(tisty_flag = "plugins")]
mod plugins {
    use windows::UI::Notifications::{
        NotificationSetting, ToastNotification, ToastNotificationManager,
    };
    use windows::core::HSTRING;

    use super::{NAMED, Toasts, escaped, loaded};
    use crate::platform::{Notice, Shows};

    const GROUP: &str = "plugins";

    pub fn shows(setting: Option<NotificationSetting>) -> Shows {
        match setting {
            None | Some(NotificationSetting::Enabled) => Shows::Yes,
            Some(_) => Shows::Off,
        }
    }

    pub fn shown(notice: &Notice) -> windows::core::Result<()> {
        let one = ToastNotification::CreateToastNotification(&loaded(&toast(notice))?)?;
        one.SetTag(&HSTRING::from(&notice.plugin))?;
        one.SetGroup(&HSTRING::from(GROUP))?;
        one.SetExpiresOnReboot(true)?;
        Toasts::here().notifier()?.Show(&one)
    }

    pub fn withdrawn() -> windows::core::Result<()> {
        let history = ToastNotificationManager::History()?;
        match Toasts::here().packaged {
            true => history.RemoveGroup(&HSTRING::from(GROUP)),
            false => history.RemoveGroupWithId(&HSTRING::from(GROUP), &HSTRING::from(NAMED)),
        }
    }

    pub fn toast(notice: &Notice) -> String {
        format!(
            r#"<toast launch="{}" activationType="protocol"><visual><binding template="ToastGeneric"><text>{}</text><text>{}</text></binding></visual><audio silent="true"/></toast>"#,
            escaped(&format!("tisty://notice?id={}", notice.id)),
            escaped(&notice.heading),
            escaped(&notice.text),
        )
    }
}

const GROUP: &str = "reminders";

const NAMED: &str = "dev.rgdevment.tisty";

// Microsoft lets an important toast through «Do not disturb» from this build on.
const URGENT_SINCE: u32 = 22_546;

fn urgent_on(build: u32) -> bool {
    build >= URGENT_SINCE
}

pub(super) fn build() -> Option<u32> {
    winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .ok()?
        .get_value::<String, _>("CurrentBuildNumber")
        .ok()?
        .trim()
        .parse()
        .ok()
}

// A thread that never joined COM still reaches WinRT while the process keeps its shared apartment alive.
#[allow(unsafe_code)]
fn joined() {
    let _ = unsafe { windows::Win32::System::Com::CoIncrementMTAUsage() };
}

struct Toasts {
    packaged: bool,
}

type Scheduled = Vec<(ScheduledToastNotification, String)>;

impl Toasts {
    fn here() -> Self {
        Self {
            packaged: crate::update::route().route == crate::update::Route::Store,
        }
    }

    fn notifier(&self) -> windows::core::Result<ToastNotifier> {
        if self.packaged {
            return ToastNotificationManager::CreateToastNotifier();
        }
        ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(NAMED))
    }

    fn ours(&self) -> windows::core::Result<(ToastNotifier, Scheduled)> {
        let notifier = self.notifier()?;
        let ours = notifier
            .GetScheduledToastNotifications()?
            .into_iter()
            .filter(|one| one.Group().is_ok_and(|group| group == GROUP))
            .filter_map(|one| {
                let tag = one.Tag().ok()?.to_string();
                Some((one, tag))
            })
            .collect();
        Ok((notifier, ours))
    }
}

impl Book for Toasts {
    fn shows(&self) -> bool {
        self.notifier()
            .and_then(|notifier| notifier.Setting())
            .is_ok_and(|setting| setting == NotificationSetting::Enabled)
    }

    fn pending(&self) -> Option<Vec<String>> {
        let (_, ours) = self.ours().ok()?;
        Some(ours.into_iter().map(|(_, tag)| tag).collect())
    }

    fn cancel(&self, keys: &[String]) {
        let Ok((notifier, ours)) = self.ours() else {
            return;
        };
        for (one, tag) in ours {
            if keys.contains(&tag) {
                let _ = notifier.RemoveFromSchedule(&one);
            }
        }
    }

    fn add(&self, ring: &Ring) -> bool {
        self.notifier()
            .and_then(|notifier| booked(&notifier, ring))
            .inspect_err(|why| {
                witness::warn(
                    channel::HERALD,
                    "Windows would not book a reminder",
                    &[("why", Fact::Why(why.message()))],
                );
            })
            .is_ok()
    }
}

fn booked(notifier: &ToastNotifier, ring: &Ring) -> windows::core::Result<()> {
    let one =
        ScheduledToastNotification::CreateScheduledToastNotification(&page(ring)?, ticks(ring.at))?;
    one.SetTag(&HSTRING::from(ring.key()))?;
    one.SetGroup(&HSTRING::from(GROUP))?;
    notifier.AddToSchedule(&one)
}

fn page(ring: &Ring) -> windows::core::Result<XmlDocument> {
    loaded(&toast(ring))
}

fn loaded(toast: &str) -> windows::core::Result<XmlDocument> {
    let page = XmlDocument::new()?;
    page.LoadXml(&HSTRING::from(toast))?;
    Ok(page)
}

fn toast(ring: &Ring) -> String {
    let quiet = match ring.heard {
        true => "",
        false => r#"<audio silent="true"/>"#,
    };
    let scenario = match ring.urgent {
        true => r#" scenario="urgent""#,
        false => "",
    };
    format!(
        r#"<toast launch="{}" activationType="protocol"{scenario}><visual><binding template="ToastGeneric"><text>{}</text><text>{}</text></binding></visual>{quiet}</toast>"#,
        escaped(&crate::viewing::task_link(&ring.task)),
        escaped(&ring.heading),
        escaped(&ring.title),
    )
}

fn escaped(text: &str) -> String {
    text.chars()
        .filter(|one| !one.is_control() || matches!(one, '\t' | '\n'))
        .fold(String::with_capacity(text.len()), |mut out, one| {
            match one {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                '\'' => out.push_str("&apos;"),
                other => out.push(other),
            }
            out
        })
}

fn ticks(at: jiff::Timestamp) -> DateTime {
    const SINCE_1601: i64 = 11_644_473_600;
    DateTime {
        UniversalTime: (at.as_second() + SINCE_1601) * 10_000_000
            + i64::from(at.subsec_nanosecond()) / 100,
    }
}

#[cfg(test)]
#[path = "notices_test.rs"]
mod tests;
