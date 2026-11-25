//! Regras de rede e energia: pausam o espelhamento (os drives montados não).

use crate::{i18n, notifier, runtime::Runtime, sync, tray};
use rheosync_core::state::Settings;
use serde::Serialize;
use std::{sync::Arc, thread, time::Duration};
use tauri::AppHandle;

#[derive(Debug, Clone, Copy, Default)]
pub struct Power {
    pub metered: bool,
    pub on_battery: bool,
    /// `None` = desconhecida ou sem bateria.
    pub percent: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Metered,
    Battery,
}

pub fn should_pause(s: &Settings, p: &Power) -> Option<Reason> {
    if s.pause_on_metered && p.metered {
        return Some(Reason::Metered);
    }
    let low = s.pause_on_battery_below.zip(p.percent).is_some_and(|(limit, now)| now < limit);
    (p.on_battery && low).then_some(Reason::Battery)
}

#[cfg(windows)]
pub fn read() -> Power {
    use windows::{
        Networking::Connectivity::{NetworkCostType, NetworkInformation},
        Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS},
    };
    let metered = NetworkInformation::GetInternetConnectionProfile()
        .and_then(|p| p.GetConnectionCost())
        .and_then(|c| {
            let kind = c.NetworkCostType()?;
            Ok(kind == NetworkCostType::Fixed
                || kind == NetworkCostType::Variable
                || c.Roaming()?
                || c.OverDataLimit()?)
        })
        .unwrap_or(false);
    let mut status = SYSTEM_POWER_STATUS::default();
    // SAFETY: ponteiro para uma struct local válida.
    let ok = unsafe { GetSystemPowerStatus(&mut status) }.is_ok();
    Power {
        metered,
        on_battery: ok && status.ACLineStatus == 0,
        percent: (ok && status.BatteryLifePercent <= 100).then_some(status.BatteryLifePercent),
    }
}

#[cfg(not(windows))]
pub fn read() -> Power {
    Power::default()
}

pub fn spawn_monitor(app: AppHandle, rt: Arc<Runtime>) {
    thread::spawn(move || loop {
        let settings = rt.state.lock().unwrap().settings.clone();
        let wanted = if settings.pause_on_metered || settings.pause_on_battery_below.is_some() {
            should_pause(&settings, &read())
        } else {
            None
        };
        let before = std::mem::replace(&mut *rt.auto_pause.lock().unwrap(), wanted);
        if before != wanted {
            match wanted {
                Some(reason) => notifier::send(
                    &app,
                    i18n::tr("Sync paused", "Sincronização pausada"),
                    match reason {
                        Reason::Metered => i18n::tr("Metered connection.", "Conexão limitada."),
                        Reason::Battery => i18n::tr("Low battery.", "Bateria baixa."),
                    },
                ),
                None => sync::enqueue_all(&rt),
            }
            tray::refresh(&rt);
        }
        thread::sleep(Duration::from_secs(20));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pauses_only_when_the_rule_is_on() {
        let mut s = Settings::default();
        let p = Power { metered: true, on_battery: true, percent: Some(10) };
        assert_eq!(should_pause(&s, &p), None);
        s.pause_on_battery_below = Some(20);
        assert_eq!(should_pause(&s, &p), Some(Reason::Battery));
        assert_eq!(should_pause(&s, &Power { on_battery: false, ..p }), None);
        assert_eq!(should_pause(&s, &Power { percent: Some(20), ..p }), None);
        assert_eq!(should_pause(&s, &Power { percent: None, ..p }), None);
        s.pause_on_metered = true;
        assert_eq!(should_pause(&s, &p), Some(Reason::Metered));
    }

    #[test]
    fn reading_the_system_does_not_fail() {
        let p = read();
        assert!(p.percent.map_or(true, |v| v <= 100));
    }
}
