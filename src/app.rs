use crate::config::{AppBackdrop, AppConfig, AppTheme, ReductMask, TrayClickAction, TrayConfig};
use crate::memory::{clean_memory, format_bytes, read_memory_snapshot, CleanReport, MemorySnapshot};
use crate::startup::{is_startup_enabled, relaunch_as_admin, set_startup_enabled};
use crate::tray_icon::write_tray_icon_file;
use crate::ui::MainWindow;
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};
use windows_reactor::*;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

thread_local! {
    static APP_SENDER: RefCell<Option<LocalSender<AppMessage>>> = const { RefCell::new(None) };
}

unsafe extern "system" fn on_ui_timer(_hwnd: HWND, _msg: u32, _id: usize, _time: u32) {
    APP_SENDER.with(|cell| {
        if let Some(sender) = cell.borrow().as_ref() {
            sender.send(AppMessage::Tick);
        }
    });
}

#[derive(Debug, Clone, PartialEq)]
pub enum SharedAppAction {
    CleanNow,
    ElevateAdmin,
    SetTheme(AppTheme),
    SetBackdrop(AppBackdrop),
    SetAlwaysOnTop(bool),
    SetStartup(bool),
    SetStartMinimized(bool),
    SetConfirmClean(bool),
    SetPortableMode(bool),
    SetMask(ReductMask),
    SetAutoCleanPercentEnabled(bool),
    SetAutoCleanPercent(u8),
    SetAutoCleanIntervalEnabled(bool),
    SetAutoCleanIntervalMins(u16),
    SetTrayConfig(TrayConfig),
    CleanMask(ReductMask),
    ExitApp,
}

#[derive(Clone, PartialEq)]
pub struct WindowInput {
    pub config: AppConfig,
    pub snapshot: MemorySnapshot,
    pub last_report: Option<CleanReport>,
    pub startup_enabled: bool,
    pub is_cleaning: bool,
    pub on_action: Callback<SharedAppAction>,
}

#[derive(Debug, Clone)]
pub enum AppMessage {
    Tick,
    Action(SharedAppAction),
    TrayActivated,
    TrayMenu(Key),
}

pub struct MemReductApp {
    config: AppConfig,
    snapshot: MemorySnapshot,
    last_report: Option<CleanReport>,
    startup_enabled: bool,
    clean_rx: Option<Receiver<CleanReport>>,
    last_auto_clean: Instant,
    tray_icon_path: PathBuf,
    tray_slot_b: bool,
    last_rendered_percent: u8,
    last_rendered_tray_cfg: TrayConfig,
    timer_id: usize,
    fast_timer: bool,
}

impl Drop for MemReductApp {
    fn drop(&mut self) {
        if self.timer_id != 0 {
            unsafe { KillTimer(std::ptr::null_mut(), self.timer_id) };
        }
        APP_SENDER.with(|cell| {
            *cell.borrow_mut() = None;
        });
    }
}

impl MemReductApp {
    fn set_timer_interval(&mut self, fast: bool) {
        if self.fast_timer == fast && self.timer_id != 0 {
            return;
        }
        if self.timer_id != 0 {
            unsafe { KillTimer(std::ptr::null_mut(), self.timer_id) };
        }
        let ms = if fast { 100 } else { 1000 };
        self.timer_id = unsafe { SetTimer(std::ptr::null_mut(), 0, ms, Some(on_ui_timer)) };
        self.fast_timer = fast;
    }

    fn refresh_tray_icon(&mut self, force: bool) {
        let pct = self.snapshot.physical.percent;
        if force
            || pct != self.last_rendered_percent
            || self.config.tray != self.last_rendered_tray_cfg
        {
            self.tray_slot_b = !self.tray_slot_b;
            self.tray_icon_path = write_tray_icon_file(self.tray_slot_b, pct, &self.config.tray);
            self.last_rendered_percent = pct;
            self.last_rendered_tray_cfg = self.config.tray.clone();
        }
    }

    fn trigger_clean_with_mask(&mut self, mask: ReductMask) {
        if self.clean_rx.is_some() {
            return;
        }
        self.last_auto_clean = Instant::now();
        let (tx, rx) = mpsc::channel();
        self.clean_rx = Some(rx);
        self.set_timer_interval(true);

        std::thread::spawn(move || {
            let report = clean_memory(mask);
            let _ = tx.send(report);
        });
    }

    fn trigger_clean(&mut self) {
        self.trigger_clean_with_mask(self.config.reduct_mask);
    }
}

impl Application for MemReductApp {
    type Input = ();
    type Message = AppMessage;

    fn create(_input: &(), context: &ApplicationContext<Self>) -> Self {
        let config = AppConfig::load();
        let snapshot = read_memory_snapshot();
        let startup_enabled = is_startup_enabled();
        let start_minimized =
            config.start_minimized || std::env::args().any(|arg| arg == "--minimized");

        let tray_icon_path = write_tray_icon_file(false, snapshot.physical.percent, &config.tray);

        APP_SENDER.with(|cell| {
            *cell.borrow_mut() = Some(context.sender());
        });
        let timer_id = unsafe { SetTimer(std::ptr::null_mut(), 0, 1000, Some(on_ui_timer)) };

        if !start_minimized {
            context.show_window("main");
        }

        Self {
            last_rendered_percent: snapshot.physical.percent,
            last_rendered_tray_cfg: config.tray.clone(),
            config,
            snapshot,
            last_report: None,
            startup_enabled,
            clean_rx: None,
            last_auto_clean: Instant::now(),
            tray_icon_path,
            tray_slot_b: false,
            timer_id,
            fast_timer: false,
        }
    }

    fn update(&mut self, message: Self::Message, context: &ApplicationContext<Self>) {
        match message {
            AppMessage::Tick => {
                // Check if background clean finished
                if let Some(rx) = &self.clean_rx {
                    if let Ok(report) = rx.try_recv() {
                        self.clean_rx = None;
                        self.last_report = Some(report);
                        self.set_timer_interval(false);
                        self.snapshot = read_memory_snapshot();
                        self.refresh_tray_icon(true);
                        return;
                    }
                }

                self.snapshot = read_memory_snapshot();
                self.refresh_tray_icon(false);

                // Automatic memory cleaning checks (with 30s cooldown against loops)
                if self.clean_rx.is_none() {
                    let since_clean = self.last_auto_clean.elapsed();
                    let pct_hit = self.config.autoreduct_enable
                        && self.snapshot.physical.percent >= self.config.autoreduct_percent
                        && since_clean >= Duration::from_secs(30);
                    let timer_hit = self.config.autoreduct_interval_enable
                        && since_clean
                            >= Duration::from_secs(
                                u64::from(self.config.autoreduct_interval_mins) * 60,
                            );

                    if pct_hit || timer_hit {
                        self.trigger_clean();
                    }
                }
            }
            AppMessage::Action(action) => {
                let mut save = true;
                match action {
                    SharedAppAction::CleanNow => {
                        save = false;
                        self.trigger_clean();
                    }
                    SharedAppAction::CleanMask(mask) => {
                        save = false;
                        self.trigger_clean_with_mask(mask);
                    }
                    SharedAppAction::ElevateAdmin => {
                        save = false;
                        if relaunch_as_admin() {
                            context.exit();
                        }
                    }
                    SharedAppAction::SetTheme(t) => self.config.theme = t,
                    SharedAppAction::SetBackdrop(b) => self.config.backdrop = b,
                    SharedAppAction::SetAlwaysOnTop(v) => self.config.always_on_top = v,
                    SharedAppAction::SetStartup(v) => {
                        save = false;
                        if set_startup_enabled(v, self.config.start_minimized) {
                            self.startup_enabled = v;
                        }
                    }
                    SharedAppAction::SetStartMinimized(v) => {
                        self.config.start_minimized = v;
                        if self.startup_enabled {
                            set_startup_enabled(true, v);
                        }
                    }
                    SharedAppAction::SetConfirmClean(v) => self.config.confirm_before_clean = v,
                    SharedAppAction::SetPortableMode(v) => {
                        save = false;
                        self.config.set_portable_mode(v);
                    }
                    SharedAppAction::SetMask(m) => self.config.reduct_mask = m,
                    SharedAppAction::SetAutoCleanPercentEnabled(v) => {
                        self.config.autoreduct_enable = v
                    }
                    SharedAppAction::SetAutoCleanPercent(v) => self.config.autoreduct_percent = v,
                    SharedAppAction::SetAutoCleanIntervalEnabled(v) => {
                        self.config.autoreduct_interval_enable = v
                    }
                    SharedAppAction::SetAutoCleanIntervalMins(v) => {
                        self.config.autoreduct_interval_mins = v
                    }
                    SharedAppAction::SetTrayConfig(tc) => {
                        self.config.tray = tc;
                        self.refresh_tray_icon(true);
                    }
                    SharedAppAction::ExitApp => {
                        save = false;
                        context.exit();
                    }
                }
                if save {
                    self.config.save();
                }
            }
            AppMessage::TrayActivated => match self.config.tray.click_action {
                TrayClickAction::ShowWindow => context.show_window("main"),
                TrayClickAction::CleanMemory => self.trigger_clean(),
            },
            AppMessage::TrayMenu(key) => match key.as_str().unwrap_or("") {
                "open" => context.show_window("main"),
                "clean" => self.trigger_clean(),
                "theme_light" => {
                    self.config.theme = AppTheme::Light;
                    self.config.save();
                }
                "theme_dark" => {
                    self.config.theme = AppTheme::Dark;
                    self.config.save();
                }
                "theme_system" => {
                    self.config.theme = AppTheme::System;
                    self.config.save();
                }
                "exit" => context.exit(),
                _ => {}
            },
        }
    }

    fn view(&self, _input: &(), context: &ApplicationViewContext<Self>) -> ApplicationView {
        let on_action = context.callback(AppMessage::Action);

        let win_input = WindowInput {
            config: self.config.clone(),
            snapshot: self.snapshot,
            last_report: self.last_report.clone(),
            startup_enabled: self.startup_enabled,
            is_cleaning: self.clean_rx.is_some(),
            on_action,
        };

        let mut app_view = ApplicationView::new().window::<MainWindow>("main", win_input);

        if self.config.tray.enabled {
            let p = &self.snapshot.physical;
            let pf = &self.snapshot.page_file;
            let tooltip = format!(
                "Mem Reduct\nRAM: {}% ({} / {})\nPage File: {}%",
                p.percent,
                format_bytes(p.used_bytes),
                format_bytes(p.total_bytes),
                pf.percent
            );

            let tray_menu = Menu::new(
                [
                    MenuItem::item("open", "Open Mem Reduct"),
                    MenuItem::item("clean", "Clean Memory"),
                    MenuItem::separator("sep1"),
                    MenuItem::item("theme_system", "Theme: System"),
                    MenuItem::item("theme_light", "Theme: Light"),
                    MenuItem::item("theme_dark", "Theme: Dark"),
                    MenuItem::separator("sep2"),
                    MenuItem::item("exit", "Exit"),
                ],
                context.callback(AppMessage::TrayMenu),
            );

            app_view = app_view.notify_icon(
                "tray",
                NotifyIcon::new(&self.tray_icon_path)
                    .tooltip(tooltip)
                    .menu(tray_menu)
                    .on_activate(context.callback(|_| AppMessage::TrayActivated)),
            );
        }

        app_view
    }
}