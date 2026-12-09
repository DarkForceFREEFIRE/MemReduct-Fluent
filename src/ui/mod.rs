pub mod autoclean_tab;
pub mod overview_tab;
pub mod regions_tab;
pub mod settings_tab;
pub mod tray_tab;

use crate::app::WindowInput;
use std::rc::Rc;
use windows_reactor::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Overview,
    Regions,
    Autoclean,
    Tray,
    Settings,
}

impl Tab {
    const fn marker(self) -> &'static str {
        match self {
            Tab::Overview => "\u{200B}",
            Tab::Regions => "\u{200B}\u{200B}",
            Tab::Autoclean => "\u{200B}\u{200B}\u{200B}",
            Tab::Tray => "\u{200B}\u{200B}\u{200B}\u{200B}",
            Tab::Settings => "\u{200B}\u{200B}\u{200B}\u{200B}\u{200B}",
        }
    }

    fn from_marker(s: &str) -> Self {
        match s.chars().count() {
            2 => Tab::Regions,
            3 => Tab::Autoclean,
            4 => Tab::Tray,
            5 => Tab::Settings,
            _ => Tab::Overview,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum WindowMessage {
    SelectTab(Tab),
    RequestClean,
    CancelConfirm,
}

pub struct MainWindow {
    active_tab: Tab,
    confirming_clean: bool,
}

impl Component for MainWindow {
    type Input = WindowInput;
    type Message = WindowMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {
            active_tab: Tab::Overview,
            confirming_clean: false,
        }
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        match message {
            WindowMessage::SelectTab(tab) => {
                self.active_tab = tab;
                self.confirming_clean = false;
            }
            WindowMessage::RequestClean => {
                self.confirming_clean = true;
            }
            WindowMessage::CancelConfirm => {
                self.confirming_clean = false;
            }
        }
    }

    fn view(&self, input: &Self::Input, context: &mut ViewContext<Self>) -> View {
        context.window_visuals(
            WindowVisuals::new()
                .theme(input.config.theme.to_window_theme())
                .backdrop(input.config.backdrop.to_system_backdrop())
                .always_on_top(input.config.always_on_top)
                .client_size(360.0, 475.0),
        );

        let nav_item = |tip: &str, glyph: &str, tab: Tab| -> View {
            SelectorBarItem::new()
                .text(tab.marker())
                .icon(Icon::font(glyph))
                .is_selected(self.active_tab == tab)
                .tooltip_with(Tooltip::text(tip).placement(TooltipPlacement::Bottom))
        };

        let sender = context.sender();
        let nav_bar = SelectorBar::new()
            .horizontal_alignment(HorizontalAlignment::Center)
            .items((
                nav_item("Memory overview", "\u{E950}", Tab::Overview),
                nav_item("Cleaning regions", "\u{E762}", Tab::Regions),
                nav_item("Automatic cleaning", "\u{E916}", Tab::Autoclean),
                nav_item("System tray", "\u{E7EF}", Tab::Tray),
                nav_item("Settings", "\u{E713}", Tab::Settings),
            ))
            .on_selected_text_changed(move |selected: Option<Rc<str>>| {
                if let Some(marker) = selected {
                    sender.send(WindowMessage::SelectTab(Tab::from_marker(&marker)));
                }
            });

        let on_action = &input.on_action;
        let body: View = match self.active_tab {
            Tab::Overview => overview_tab::view(
                input,
                self.confirming_clean,
                context.message(WindowMessage::RequestClean),
                context.message(WindowMessage::CancelConfirm),
                on_action,
            ),
            Tab::Regions => regions_tab::view(input.config.reduct_mask, on_action),
            Tab::Autoclean => autoclean_tab::view(&input.config, on_action),
            Tab::Tray => {
                tray_tab::view(&input.config.tray, input.snapshot.physical.percent, on_action)
            }
            Tab::Settings => settings_tab::view(input, on_action),
        };

        let scroll_body = Border::new()
            .padding(Thickness::new(0.0, 0.0, 14.0, 0.0))
            .content(body);

        let action_footer = if self.active_tab == Tab::Overview {
            overview_tab::action_view(
                input,
                self.confirming_clean,
                context.message(WindowMessage::RequestClean),
                context.message(WindowMessage::CancelConfirm),
                on_action,
            )
        } else {
            TextBlock::new().text("").into()
        };

        let root = Border::new()
            .padding(Thickness::new(10.0, 4.0, 6.0, 10.0))
            .content(
                Grid::new()
                    .rows([GridLength::Auto, GridLength::STAR, GridLength::Auto])
                    .row_spacing(6.0)
                    .children((
                        nav_bar.grid_row(0),
                        ScrollViewer::new().grid_row(1).content(scroll_body),
                        Border::new()
                            .padding(Thickness::new(0.0, 0.0, 14.0, 0.0))
                            .grid_row(2)
                            .content(action_footer),
                    )),
            );

        context.window_frame("Mem Reduct", root)
    }
}