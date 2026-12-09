use crate::app::{SharedAppAction, WindowInput};
use crate::config::ReductMask;
use crate::memory::{format_bytes, MemoryBar};
use windows_reactor::*;

fn memory_card(title: &str, bar: MemoryBar) -> View {
    let subtitle = format!(
        "Used: {}  •  Free: {}  •  Total: {}",
        format_bytes(bar.used_bytes),
        format_bytes(bar.free_bytes),
        format_bytes(bar.total_bytes),
    );

    Border::new()
        .padding(Thickness::new(10.0, 6.0, 10.0, 6.0))
        .corner_radius(CornerRadius::uniform(6.0))
        .border_thickness(Thickness::uniform(1.0))
        .content(
            Grid::new()
                .columns([GridLength::STAR, GridLength::Auto])
                .column_spacing(10.0)
                .children((
                    StackPanel::new()
                        .spacing(4.0)
                        .vertical_alignment(VerticalAlignment::Center)
                        .grid_column(0)
                        .children((
                            TextBlock::new().text(title).font_size(13.0),
                            TextBlock::new()
                                .text(subtitle)
                                .font_size(11.0)
                                .text_wrapping(TextWrapping::Wrap),
                        )),
                    Grid::new()
                        .width(58.0)
                        .height(58.0)
                        .grid_column(1)
                        .children((
                            Ellipse::new()
                                .width(58.0)
                                .height(58.0)
                                .fill(Color::argb(0, 0, 0, 0))
                                .stroke(Color::argb(255, 62, 68, 76))
                                .stroke_thickness(5.0),
                            ProgressRing::new()
                                .minimum(0.0)
                                .maximum(100.0)
                                .value(bar.percent as f64)
                                .is_indeterminate(false)
                                .width(58.0)
                                .height(58.0),
                            TextBlock::new()
                                .text(format!("{}%", bar.percent))
                                .font_size(12.0)
                                .horizontal_alignment(HorizontalAlignment::Center)
                                .vertical_alignment(VerticalAlignment::Center),
                        )),
                )),
        )
        .into()
}

fn clean_flyout(on_action: &Callback<SharedAppAction>) -> Flyout {
    let mut m_ws = ReductMask::empty();
    m_ws.working_set = true;
    let mut m_sfc = ReductMask::empty();
    m_sfc.system_file_cache = true;
    let mut m_mfc = ReductMask::empty();
    m_mfc.modified_file_cache = true;
    let mut m_mpl = ReductMask::empty();
    m_mpl.modified_list = true;
    let mut m_sl = ReductMask::empty();
    m_sl.standby_list = true;
    let mut m_sl0 = ReductMask::empty();
    m_sl0.standby_priority0_list = true;
    let mut m_reg = ReductMask::empty();
    m_reg.registry_cache = true;
    let mut m_comb = ReductMask::empty();
    m_comb.combine_memory_lists = true;

    let item = |label: &str, mask: ReductMask| -> View {
        let cb = on_action.clone();
        Button::new()
            .content(label)
            .horizontal_alignment(HorizontalAlignment::Stretch)
            .horizontal_content_alignment(HorizontalAlignment::Left)
            .on_click(move || cb.call(SharedAppAction::CleanMask(mask)))
            .into()
    };

    Flyout::rich(
        StackPanel::new().spacing(2.0).width(240.0).children((
            item("Working set", m_ws),
            item("System file cache", m_sfc),
            item("Modified file cache", m_mfc),
            item("Modified page list*", m_mpl),
            item("Standby list*", m_sl),
            item("Standby list (without priority)", m_sl0),
            item("Registry cache (win8.1+)", m_reg),
            item("Combine memory lists (win10+)", m_comb),
        )),
    )
    .placement(FlyoutPlacement::Top)
}

pub fn view(
    input: &WindowInput,
    _confirming_clean: bool,
    _on_request_confirm: Callback<()>,
    _on_cancel_confirm: Callback<()>,
    _on_action: &Callback<SharedAppAction>,
) -> View {
    let snap = input.snapshot;
    let mut items: Vec<View> = vec![
        memory_card("Physical memory", snap.physical),
        memory_card("Page file", snap.page_file),
        memory_card("System working set", snap.system_cache),
    ];

    if let Some(report) = &input.last_report {
        items.push(
            TextBlock::new()
                .text(report.status_message.clone())
                .font_size(11.0)
                .text_wrapping(TextWrapping::Wrap)
                .into(),
        );
    }

    StackPanel::new().spacing(7.0).children(items).into()
}

pub fn action_view(
    input: &WindowInput,
    confirming_clean: bool,
    on_request_confirm: Callback<()>,
    on_cancel_confirm: Callback<()>,
    on_action: &Callback<SharedAppAction>,
) -> View {
    let snap = input.snapshot;

    if !snap.is_elevated {
        let cb_elev = on_action.clone();
        Button::new()
            .horizontal_alignment(HorizontalAlignment::Stretch)
            .on_click(move || cb_elev.call(SharedAppAction::ElevateAdmin))
            .content(
                StackPanel::new()
                    .orientation(Orientation::Horizontal)
                    .spacing(8.0)
                    .horizontal_alignment(HorizontalAlignment::Center)
                    .children((
                        FontIcon::new().glyph("\u{EA18}").font_size(14.0),
                        TextBlock::new()
                            .text("Elevate (Admin) to Clean Memory")
                            .font_size(13.0),
                    )),
            )
            .into()
    } else if confirming_clean {
        let cb_clean = on_action.clone();
        let cancel_cb = on_cancel_confirm.clone();
        Border::new()
            .padding(Thickness::uniform(8.0))
            .corner_radius(CornerRadius::uniform(6.0))
            .border_thickness(Thickness::uniform(1.0))
            .content(
                StackPanel::new().spacing(6.0).children((
                    TextBlock::new()
                        .text("Clean selected memory regions?")
                        .font_size(12.0),
                    StackPanel::new()
                        .orientation(Orientation::Horizontal)
                        .spacing(6.0)
                        .children((
                            Button::new().content("Confirm").on_click(move || {
                                cancel_cb.call(());
                                cb_clean.call(SharedAppAction::CleanNow);
                            }),
                            Button::new().content("Cancel").on_click(on_cancel_confirm),
                        )),
                )),
            )
            .into()
    } else {
        let label = if input.is_cleaning {
            "Cleaning memory..."
        } else {
            "Clean memory"
        };
        let split = if input.config.confirm_before_clean {
            SplitButton::new()
                .content(label)
                .is_enabled(!input.is_cleaning)
                .horizontal_alignment(HorizontalAlignment::Stretch)
                .on_click(on_request_confirm)
        } else {
            let cb_clean = on_action.clone();
            SplitButton::new()
                .content(label)
                .is_enabled(!input.is_cleaning)
                .horizontal_alignment(HorizontalAlignment::Stretch)
                .on_click(move || cb_clean.call(SharedAppAction::CleanNow))
        };

        split.flyout_with(clean_flyout(on_action))
    }
}