use crate::app::{SharedAppAction, WindowInput};
use crate::config::{AppBackdrop, AppConfig, AppTheme};
use windows_reactor::*;

pub fn view(input: &WindowInput, on_action: &Callback<SharedAppAction>) -> View {
    let cfg = &input.config;

    let theme_names: Vec<&str> = AppTheme::ALL.iter().map(|t| t.label()).collect();
    let backdrop_names: Vec<&str> = AppBackdrop::ALL.iter().map(|b| b.label()).collect();

    let cb_theme = on_action.clone();
    let cb_backdrop = on_action.clone();
    let cb_aot = on_action.clone();
    let cb_startup = on_action.clone();
    let cb_min = on_action.clone();
    let cb_confirm = on_action.clone();
    let cb_portable = on_action.clone();
    let cb_exit = on_action.clone();

    let is_portable = AppConfig::is_portable_active();

    StackPanel::new()
        .spacing(12.0)
        .children((
            TextBlock::new()
                .text("Appearance & General")
                .font_size(15.0),
            Grid::new()
                .columns([GridLength::STAR, GridLength::STAR])
                .column_spacing(8.0)
                .children((
                    ComboBox::new()
                        .header("Color Theme")
                        .items_source(theme_names)
                        .selected_index(Some(cfg.theme.to_index()))
                        .grid_column(0)
                        .on_selection_changed(move |idx| {
                            if let Some(i) = idx {
                                cb_theme.call(SharedAppAction::SetTheme(AppTheme::from_index(i)));
                            }
                        }),
                    ComboBox::new()
                        .header("Window Backdrop")
                        .items_source(backdrop_names)
                        .selected_index(Some(cfg.backdrop.to_index()))
                        .grid_column(1)
                        .on_selection_changed(move |idx| {
                            if let Some(i) = idx {
                                cb_backdrop.call(SharedAppAction::SetBackdrop(
                                    AppBackdrop::from_index(i),
                                ));
                            }
                        }),
                )),
            ToggleSwitch::new()
                .header("Always on top")
                .is_on(cfg.always_on_top)
                .on_toggled(move |on| cb_aot.call(SharedAppAction::SetAlwaysOnTop(on))),
            ToggleSwitch::new()
                .header("Start with Windows (HKCU Run)")
                .is_on(input.startup_enabled)
                .on_toggled(move |on| cb_startup.call(SharedAppAction::SetStartup(on))),
            ToggleSwitch::new()
                .header("Start minimized to system tray")
                .is_on(cfg.start_minimized)
                .on_toggled(move |on| cb_min.call(SharedAppAction::SetStartMinimized(on))),
            ToggleSwitch::new()
                .header("Ask confirmation before manual clean")
                .is_on(cfg.confirm_before_clean)
                .on_toggled(move |on| cb_confirm.call(SharedAppAction::SetConfirmClean(on))),
            ToggleSwitch::new()
                .header("Portable mode (store memreduct.json beside .exe)")
                .is_on(is_portable)
                .on_toggled(move |on| cb_portable.call(SharedAppAction::SetPortableMode(on))),
            TextBlock::new()
                .text(format!(
                    "Config file: {}",
                    AppConfig::active_config_path().display()
                ))
                .font_size(11.0)
                .text_wrapping(TextWrapping::Wrap),
            Button::new()
                .content("Exit Mem Reduct completely")
                .horizontal_alignment(HorizontalAlignment::Stretch)
                .on_click(move || cb_exit.call(SharedAppAction::ExitApp)),
        ))
        .into()
}