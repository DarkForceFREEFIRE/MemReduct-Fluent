use crate::app::SharedAppAction;
use crate::config::AppConfig;
use windows_reactor::*;

pub fn view(config: &AppConfig, on_action: &Callback<SharedAppAction>) -> View {
    let cb1 = on_action.clone();
    let cb2 = on_action.clone();
    let cb3 = on_action.clone();
    let cb4 = on_action.clone();

    StackPanel::new()
        .spacing(14.0)
        .children((
            TextBlock::new().text("Automatic Cleaning").font_size(15.0),
            Border::new()
                .padding(Thickness::uniform(12.0))
                .corner_radius(CornerRadius::uniform(8.0))
                .border_thickness(Thickness::uniform(1.0))
                .content(
                    StackPanel::new().spacing(8.0).children((
                        ToggleSwitch::new()
                            .header("Clean when physical RAM exceeds threshold")
                            .is_on(config.autoreduct_enable)
                            .on_toggled(move |on| {
                                cb1.call(SharedAppAction::SetAutoCleanPercentEnabled(on))
                            }),
                        TextBlock::new()
                            .text(format!("Threshold: {}%", config.autoreduct_percent))
                            .font_size(12.0),
                        Slider::new()
                            .minimum(50.0)
                            .maximum(99.0)
                            .value(config.autoreduct_percent as f64)
                            .is_enabled(config.autoreduct_enable)
                            .on_value_changed(move |v: f64| {
                                cb2.call(SharedAppAction::SetAutoCleanPercent(
                                    v.round().clamp(50.0, 99.0) as u8,
                                ))
                            }),
                    )),
                ),
            Border::new()
                .padding(Thickness::uniform(12.0))
                .corner_radius(CornerRadius::uniform(8.0))
                .border_thickness(Thickness::uniform(1.0))
                .content(
                    StackPanel::new().spacing(8.0).children((
                        ToggleSwitch::new()
                            .header("Clean periodically on a timer")
                            .is_on(config.autoreduct_interval_enable)
                            .on_toggled(move |on| {
                                cb3.call(SharedAppAction::SetAutoCleanIntervalEnabled(on))
                            }),
                        TextBlock::new()
                            .text(format!("Every {} minutes", config.autoreduct_interval_mins))
                            .font_size(12.0),
                        Slider::new()
                            .minimum(1.0)
                            .maximum(120.0)
                            .value(config.autoreduct_interval_mins as f64)
                            .is_enabled(config.autoreduct_interval_enable)
                            .on_value_changed(move |v: f64| {
                                cb4.call(SharedAppAction::SetAutoCleanIntervalMins(
                                    v.round().clamp(1.0, 120.0) as u16,
                                ))
                            }),
                    )),
                ),
            TextBlock::new()
                .text(format!(
                    "Status: Threshold {} • Timer {}",
                    if config.autoreduct_enable {
                        "Active"
                    } else {
                        "Off"
                    },
                    if config.autoreduct_interval_enable {
                        "Active"
                    } else {
                        "Off"
                    }
                ))
                .font_size(12.0),
        ))
        .into()
}