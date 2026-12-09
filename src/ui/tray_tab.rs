use crate::app::SharedAppAction;
use crate::config::{ColorPreset, TrayClickAction, TrayConfig, TrayIconStyle, TrayTextSize};
use crate::tray_icon::effective_tray_colors;
use windows_reactor::*;

pub fn view(
    tray: &TrayConfig,
    current_percent: u8,
    on_action: &Callback<SharedAppAction>,
) -> View {
    let (fg, bg) = effective_tray_colors(current_percent, tray);
    let preview_bg = if tray.transparent_bg {
        Color::argb(0, 0, 0, 0)
    } else {
        Color::argb(bg.a, bg.r, bg.g, bg.b)
    };
    let preview_fg = Color::argb(fg.a, fg.r, fg.g, fg.b);
    let preview_radius = match tray.icon_style {
        TrayIconStyle::FluentRounded => 8.0,
        TrayIconStyle::Pill => 13.0,
        TrayIconStyle::Circle => 17.0,
        TrayIconStyle::ClassicSquare => 0.0,
    };
    let preview_font = match tray.text_size {
        TrayTextSize::Compact => 11.0,
        TrayTextSize::Medium => 14.0,
        TrayTextSize::Large => 17.0,
    };

    let preset_names: Vec<&str> = ColorPreset::ALL.iter().map(|c| c.label()).collect();
    let click_names: Vec<&str> = TrayClickAction::ALL.iter().map(|a| a.label()).collect();
    let style_names: Vec<&str> = TrayIconStyle::ALL.iter().map(|s| s.label()).collect();
    let size_names: Vec<&str> = TrayTextSize::ALL.iter().map(|s| s.label()).collect();

    let cb_en = on_action.clone();
    let cb_pct = on_action.clone();
    let cb_trans = on_action.clone();
    let cb_border = on_action.clone();
    let cb_bold = on_action.clone();
    let cb_style = on_action.clone();
    let cb_size = on_action.clone();
    let cb_txt = on_action.clone();
    let cb_bg = on_action.clone();
    let cb_warn_lvl = on_action.clone();
    let cb_warn_col = on_action.clone();
    let cb_dng_lvl = on_action.clone();
    let cb_dng_col = on_action.clone();
    let cb_click = on_action.clone();
    let cb_reset = on_action.clone();

    let tray_for_en = tray.clone();
    let mut updated_pct = tray.clone();
    updated_pct.show_percentage_text = !updated_pct.show_percentage_text;
    let mut updated_trans = tray.clone();
    updated_trans.transparent_bg = !updated_trans.transparent_bg;
    let mut updated_border = tray.clone();
    updated_border.draw_border = !updated_border.draw_border;
    let mut updated_bold = tray.clone();
    updated_bold.bold_text = !updated_bold.bold_text;

    let tray_for_style = tray.clone();
    let tray_for_size = tray.clone();
    let tray_for_txt = tray.clone();
    let tray_for_bg = tray.clone();
    let tray_for_wlvl = tray.clone();
    let tray_for_wcol = tray.clone();
    let tray_for_dlvl = tray.clone();
    let tray_for_dcol = tray.clone();
    let tray_for_click = tray.clone();

    StackPanel::new()
        .spacing(8.0)
        .children((
            Grid::new()
                .columns([GridLength::STAR, GridLength::Auto])
                .children((
                    TextBlock::new()
                        .text("System Tray Icon")
                        .font_size(14.0)
                        .vertical_alignment(VerticalAlignment::Center)
                        .grid_column(0),
                    Border::new()
                        .width(34.0)
                        .height(34.0)
                        .background(preview_bg)
                        .border_brush(preview_fg)
                        .border_thickness(Thickness::uniform(if tray.draw_border {
                            1.5
                        } else {
                            0.0
                        }))
                        .corner_radius(CornerRadius::uniform(preview_radius))
                        .grid_column(1)
                        .content(
                            TextBlock::new()
                                .text(if tray.show_percentage_text {
                                    format!("{current_percent}")
                                } else {
                                    "M".to_string()
                                })
                                .foreground(preview_fg)
                                .font_size(preview_font)
                                .horizontal_alignment(HorizontalAlignment::Center)
                                .vertical_alignment(VerticalAlignment::Center),
                        ),
                )),
            ToggleSwitch::new()
                .header("Show tray icon")
                .is_on(tray.enabled)
                .on_toggled(move |on| {
                    let mut next = tray_for_en.clone();
                    next.enabled = on;
                    cb_en.call(SharedAppAction::SetTrayConfig(next));
                }),
            Grid::new()
                .columns([GridLength::STAR, GridLength::STAR])
                .column_spacing(8.0)
                .children((
                    ComboBox::new()
                        .header("Icon shape")
                        .items_source(style_names)
                        .selected_index(Some(tray.icon_style.to_index()))
                        .grid_column(0)
                        .on_selection_changed(move |idx| {
                            if let Some(i) = idx {
                                let mut next = tray_for_style.clone();
                                next.icon_style = TrayIconStyle::from_index(i);
                                next.round_corners =
                                    next.icon_style != TrayIconStyle::ClassicSquare;
                                cb_style.call(SharedAppAction::SetTrayConfig(next));
                            }
                        }),
                    ComboBox::new()
                        .header("Text size")
                        .items_source(size_names)
                        .selected_index(Some(tray.text_size.to_index()))
                        .grid_column(1)
                        .on_selection_changed(move |idx| {
                            if let Some(i) = idx {
                                let mut next = tray_for_size.clone();
                                next.text_size = TrayTextSize::from_index(i);
                                cb_size.call(SharedAppAction::SetTrayConfig(next));
                            }
                        }),
                )),
            ComboBox::new()
                .header("Tray click action")
                .items_source(click_names)
                .selected_index(Some(tray.click_action.to_index()))
                .on_selection_changed(move |idx| {
                    if let Some(i) = idx {
                        let mut next = tray_for_click.clone();
                        next.click_action = TrayClickAction::from_index(i);
                        cb_click.call(SharedAppAction::SetTrayConfig(next));
                    }
                }),
            CheckBox::new()
                .content("Show memory percentage")
                .is_checked(tray.show_percentage_text)
                .on_click(move || cb_pct.call(SharedAppAction::SetTrayConfig(updated_pct.clone()))),
            CheckBox::new()
                .content("Bold digits (larger stroke)")
                .is_checked(tray.bold_text)
                .on_click(move || {
                    cb_bold.call(SharedAppAction::SetTrayConfig(updated_bold.clone()))
                }),
            CheckBox::new()
                .content("Transparent background")
                .is_checked(tray.transparent_bg)
                .on_click(move || {
                    cb_trans.call(SharedAppAction::SetTrayConfig(updated_trans.clone()))
                }),
            CheckBox::new()
                .content("Draw border")
                .is_checked(tray.draw_border)
                .on_click(move || {
                    cb_border.call(SharedAppAction::SetTrayConfig(updated_border.clone()))
                }),
            Grid::new()
                .columns([GridLength::STAR, GridLength::STAR])
                .column_spacing(8.0)
                .children((
                    ComboBox::new()
                        .header("Text color")
                        .items_source(preset_names.clone())
                        .selected_index(Some(tray.text_color.to_index()))
                        .grid_column(0)
                        .on_selection_changed(move |idx| {
                            if let Some(i) = idx {
                                let mut next = tray_for_txt.clone();
                                next.text_color = ColorPreset::from_index(i);
                                cb_txt.call(SharedAppAction::SetTrayConfig(next));
                            }
                        }),
                    ComboBox::new()
                        .header("Background color")
                        .items_source(preset_names.clone())
                        .selected_index(Some(tray.bg_color.to_index()))
                        .grid_column(1)
                        .on_selection_changed(move |idx| {
                            if let Some(i) = idx {
                                let mut next = tray_for_bg.clone();
                                next.bg_color = ColorPreset::from_index(i);
                                cb_bg.call(SharedAppAction::SetTrayConfig(next));
                            }
                        }),
                )),
            TextBlock::new()
                .text(format!("Warning threshold: {}%", tray.warning_level))
                .font_size(12.0),
            Slider::new()
                .minimum(30.0)
                .maximum(95.0)
                .value(tray.warning_level as f64)
                .on_value_changed(move |v: f64| {
                    let mut next = tray_for_wlvl.clone();
                    next.warning_level = v.round().clamp(30.0, 95.0) as u8;
                    cb_warn_lvl.call(SharedAppAction::SetTrayConfig(next));
                }),
            ComboBox::new()
                .header("Warning color")
                .items_source(preset_names.clone())
                .selected_index(Some(tray.warning_color.to_index()))
                .on_selection_changed(move |idx| {
                    if let Some(i) = idx {
                        let mut next = tray_for_wcol.clone();
                        next.warning_color = ColorPreset::from_index(i);
                        cb_warn_col.call(SharedAppAction::SetTrayConfig(next));
                    }
                }),
            TextBlock::new()
                .text(format!("Danger threshold: {}%", tray.danger_level))
                .font_size(12.0),
            Slider::new()
                .minimum(50.0)
                .maximum(99.0)
                .value(tray.danger_level as f64)
                .on_value_changed(move |v: f64| {
                    let mut next = tray_for_dlvl.clone();
                    next.danger_level = v.round().clamp(50.0, 99.0) as u8;
                    cb_dng_lvl.call(SharedAppAction::SetTrayConfig(next));
                }),
            ComboBox::new()
                .header("Danger color")
                .items_source(preset_names)
                .selected_index(Some(tray.danger_color.to_index()))
                .on_selection_changed(move |idx| {
                    if let Some(i) = idx {
                        let mut next = tray_for_dcol.clone();
                        next.danger_color = ColorPreset::from_index(i);
                        cb_dng_col.call(SharedAppAction::SetTrayConfig(next));
                    }
                }),
            Button::new()
                .content("Reset tray icon to Fluent default")
                .horizontal_alignment(HorizontalAlignment::Stretch)
                .on_click(move || {
                    cb_reset.call(SharedAppAction::SetTrayConfig(TrayConfig::default()))
                }),
        ))
        .into()
}