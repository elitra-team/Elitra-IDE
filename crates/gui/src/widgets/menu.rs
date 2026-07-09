use egui::Ui;

use crate::theme::Theme;

pub struct MenuBar;

pub struct MenuAction {
    pub kind: MenuActionKind,
}

#[derive(Clone)]
pub enum MenuActionKind {
    NewFile,
    OpenFile,
    SaveFile,
    SaveAs,
    CloseTab,
    Undo,
    Redo,
    SelectAll,
    ToggleExplorer,
    ToggleFindReplace,
    ToggleTerminal,
    OpenCommandPalette,
    GoToLine,
    QuickOpen,
    GlobalSearch,
    OpenSettings,
    ToggleTheme,
    About,
}

impl MenuBar {
    pub fn show(ui: &mut Ui, theme: &Theme) -> Option<MenuAction> {
        let mut action = None;

        ui.spacing_mut().item_spacing.x = 0.0;
        ui.spacing_mut().button_padding = egui::vec2(10.0, 4.0);

        let menu_items: &[(&str, &[(&str, &str, MenuActionKind)])] = &[
            ("File", &[
                ("New File",     "Ctrl+N",   MenuActionKind::NewFile),
                ("Open File...", "Ctrl+O",   MenuActionKind::OpenFile),
                ("",             "",         MenuActionKind::NewFile),
                ("Save",         "Ctrl+S",   MenuActionKind::SaveFile),
                ("Save As...",   "Ctrl+Shift+S", MenuActionKind::SaveAs),
                ("",             "",         MenuActionKind::NewFile),
                ("Close Tab",    "Ctrl+W",   MenuActionKind::CloseTab),
                ("",             "",         MenuActionKind::NewFile),
                ("Quick Open...", "Ctrl+P",  MenuActionKind::QuickOpen),
            ]),
            ("Edit", &[
                ("Undo",           "Ctrl+Z",       MenuActionKind::Undo),
                ("Redo",           "Ctrl+Shift+Z", MenuActionKind::Redo),
                ("",               "",             MenuActionKind::NewFile),
                ("Select All",     "Ctrl+A",       MenuActionKind::SelectAll),
                ("",               "",             MenuActionKind::NewFile),
                ("Find & Replace", "Ctrl+H",       MenuActionKind::ToggleFindReplace),
                ("Go to Line...",  "Ctrl+G",       MenuActionKind::GoToLine),
                ("Global Search",  "Ctrl+Shift+G", MenuActionKind::GlobalSearch),
            ]),
            ("View", &[
                ("Explorer",         "Ctrl+B",       MenuActionKind::ToggleExplorer),
                ("Terminal",         "Ctrl+`",       MenuActionKind::ToggleTerminal),
                ("Command Palette",  "Ctrl+Shift+P", MenuActionKind::OpenCommandPalette),
                ("",                 "",             MenuActionKind::NewFile),
                ("Toggle Theme",     "",             MenuActionKind::ToggleTheme),
                ("Settings",         "",             MenuActionKind::OpenSettings),
            ]),
            ("Help", &[
                ("About Elitra IDE", "", MenuActionKind::About),
            ]),
        ];

        for (menu_name, items) in menu_items {
            ui.menu_button(
                egui::RichText::new(*menu_name)
                    .color(theme.text_dim)
                    .size(12.5),
                |ui| {
                    ui.style_mut().spacing.item_spacing = egui::vec2(10.0, 2.0);
                    ui.style_mut().spacing.button_padding = egui::vec2(12.0, 4.0);

                    ui.add_space(2.0);

                    for (label, shortcut, kind) in *items {
                        if label.is_empty() {
                            ui.add_space(2.0);
                            ui.separator();
                            ui.add_space(2.0);
                            continue;
                        }

                        let btn = egui::Button::new(
                            egui::RichText::new(*label)
                                .color(theme.text)
                                .size(12.0),
                        )
                        .fill(egui::Color32::TRANSPARENT)
                        .corner_radius(egui::CornerRadius::same(6));

                        let resp = ui.add(btn);

                        if resp.hovered() {
                            ui.painter().rect_filled(
                                resp.rect,
                                6.0,
                                theme.hover_bg,
                            );
                        }

                        if !shortcut.is_empty() {
                            let text_pos = egui::pos2(
                                resp.rect.right() - 12.0,
                                resp.rect.center().y,
                            );
                            ui.painter().text(
                                text_pos,
                                egui::Align2::RIGHT_CENTER,
                                *shortcut,
                                egui::FontId::proportional(10.5),
                                theme.text_muted,
                            );
                        }

                        if resp.clicked() {
                            action = Some(MenuAction { kind: kind.clone() });
                            ui.close_menu();
                        }
                    }

                    ui.add_space(2.0);
                },
            );
        }

        action
    }
}
