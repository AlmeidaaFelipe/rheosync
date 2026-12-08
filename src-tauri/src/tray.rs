//! Menu da bandeja (SDD 7.5): status, pausar, configurações, sair.

use crate::{i18n::tr, mounts, runtime::Runtime, sync};
use std::sync::{atomic::Ordering, Arc};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};

pub fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// Atualiza o texto de status do menu.
pub fn refresh(rt: &Runtime) {
    let text = if rt.paused.load(Ordering::Relaxed) || rt.auto_pause.lock().unwrap().is_some() {
        tr("Rheosync — sync paused", "Rheosync — sincronização pausada").to_string()
    } else if rt.statuses.lock().unwrap().values().any(|s| s == "syncing") {
        tr("Rheosync — syncing…", "Rheosync — sincronizando…").to_string()
    } else {
        match rt.last_sync.lock().unwrap().as_deref() {
            Some(t) => format!("{} {t}", tr("Rheosync — last sync", "Rheosync — última sincronização")),
            None => tr("Rheosync — never synced", "Rheosync — nunca sincronizado").to_string(),
        }
    };
    if let Some(item) = rt.tray_status.lock().unwrap().as_ref() {
        let _ = item.set_text(text);
    }
}

/// Reaplica o idioma atual aos textos do menu.
pub fn relabel(rt: &Runtime) {
    if let Some((pause, settings, quit)) = rt.tray_labels.lock().unwrap().as_ref() {
        let _ = pause.set_text(tr("Pause sync", "Pausar sincronização"));
        let _ = settings.set_text(tr("Settings", "Configurações"));
        let _ = quit.set_text(tr("Quit", "Sair"));
    }
    refresh(rt);
}

pub fn set_paused(rt: &Runtime, paused: bool) {
    rt.paused.store(paused, Ordering::Relaxed);
    sync::restart_watchers(rt);
    if !paused {
        sync::enqueue_all(rt);
    }
    refresh(rt);
}

pub fn build(app: &AppHandle, rt: Arc<Runtime>) -> tauri::Result<()> {
    let status = MenuItem::with_id(app, "status", tr("Rheosync — never synced", "Rheosync — nunca sincronizado"), false, None::<&str>)?;
    let pause = CheckMenuItem::with_id(app, "pause", tr("Pause sync", "Pausar sincronização"), true, false, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", tr("Settings", "Configurações"), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", tr("Quit", "Sair"), true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&status, &pause, &sep, &settings, &quit])?;
    *rt.tray_status.lock().unwrap() = Some(status);
    *rt.tray_labels.lock().unwrap() = Some((pause.clone(), settings.clone(), quit.clone()));

    let rt_menu = rt.clone();
    let pause_item = pause.clone();
    let builder = TrayIconBuilder::with_id("main")
        .menu(&menu)
        .tooltip("Rheosync")
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "pause" => set_paused(&rt_menu, pause_item.is_checked().unwrap_or(false)),
            "settings" => show_main(app),
            "quit" => {
                mounts::unmount_all(&rt_menu);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                show_main(tray.app_handle());
            }
        });
    // Recorte sem margem: o ícone do app fica minúsculo na bandeja.
    builder.icon(tauri::include_image!("icons/tray.png")).build(app)?;
    Ok(())
}
