use egui::Color32;

#[derive(Debug, Clone)]
pub struct Theme {
    pub name: &'static str,

    pub editor_bg: Color32,
    pub sidebar_bg: Color32,
    pub title_bar_bg: Color32,
    pub tab_bar_bg: Color32,
    pub tab_active_bg: Color32,
    pub tab_hover_bg: Color32,
    pub status_bg: Color32,

    pub border: Color32,
    pub border_light: Color32,

    pub text: Color32,
    pub text_dim: Color32,
    pub text_muted: Color32,

    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_bg: Color32,

    pub selection: Color32,
    pub selection_bg: Color32,
    pub current_line: Color32,
    pub matching_bracket: Color32,
    pub cursor: Color32,

    pub hover_bg: Color32,
    pub active_bg: Color32,

    pub line_number: Color32,
    pub line_number_active: Color32,
    pub gutter_bg: Color32,

    pub scrollbar_bg: Color32,
    pub scrollbar_thumb: Color32,

    pub syntax_keyword: Color32,
    pub syntax_string: Color32,
    pub syntax_comment: Color32,
    pub syntax_number: Color32,
    pub syntax_type: Color32,
    pub syntax_function: Color32,
    pub syntax_macro: Color32,
    pub syntax_attribute: Color32,
    pub syntax_lifetime: Color32,
    pub syntax_punctuation: Color32,
    pub syntax_operator: Color32,

    pub button_bg: Color32,
    pub button_hover: Color32,
    pub button_text: Color32,
    pub input_bg: Color32,
    pub input_border: Color32,

    pub success: Color32,
    pub warning: Color32,
    pub error: Color32,
}

impl Theme {
    pub fn from_config(config: &elitra_core::ElitraConfig) -> Self {
        let tc = &config.theme;
        Self {
            name: Box::leak(tc.name.clone().into_boxed_str()),
            editor_bg: hex(&tc.editor_bg),
            sidebar_bg: hex(&tc.sidebar_bg),
            title_bar_bg: hex(&tc.title_bar_bg),
            tab_bar_bg: hex(&tc.tab_bar_bg),
            tab_active_bg: hex(&tc.tab_active_bg),
            tab_hover_bg: hover_color(&tc.tab_active_bg),
            status_bg: hex(&tc.status_bg),
            border: hex(&tc.border),
            border_light: lighten(&tc.border),
            text: hex(&tc.text),
            text_dim: hex(&tc.text_dim),
            text_muted: hex(&tc.text_muted),
            accent: hex(&tc.accent),
            accent_hover: darken(&tc.accent),
            accent_bg: hex(&tc.accent),
            selection: hex(&tc.selection),
            selection_bg: with_alpha(&tc.accent, 50),
            current_line: with_alpha(&tc.current_line, 100),
            matching_bracket: hex(&tc.matching_bracket),
            cursor: hex(&tc.cursor),
            hover_bg: hex(&tc.hover_bg),
            active_bg: hex(&tc.current_line),
            line_number: hex(&tc.line_number),
            line_number_active: lighten(&tc.line_number),
            gutter_bg: hex(&tc.sidebar_bg),
            scrollbar_bg: hex(&tc.sidebar_bg),
            scrollbar_thumb: hex(&tc.scrollbar_thumb),
            syntax_keyword: hex(&tc.syntax_keyword),
            syntax_string: hex(&tc.syntax_string),
            syntax_comment: hex(&tc.syntax_comment),
            syntax_number: hex(&tc.syntax_number),
            syntax_type: hex(&tc.syntax_type),
            syntax_function: hex(&tc.syntax_function),
            syntax_macro: hex(&tc.syntax_macro),
            syntax_attribute: hex(&tc.syntax_attribute),
            syntax_lifetime: hex(&tc.syntax_lifetime),
            syntax_punctuation: hex(&tc.syntax_punctuation),
            syntax_operator: hex(&tc.syntax_operator),
            button_bg: hex(&tc.button_bg),
            button_hover: lighten(&tc.button_bg),
            button_text: hex(&tc.text),
            input_bg: hex(&tc.input_bg),
            input_border: hex(&tc.input_border),
            success: hex(&tc.success),
            warning: hex(&tc.warning),
            error: hex(&tc.error),
        }
    }

    pub fn dark() -> Self {
        Self {
            name: "Dark",

            editor_bg:         rgb(25, 25, 38),
            sidebar_bg:        rgb(20, 20, 32),
            title_bar_bg:      rgb(18, 18, 28),
            tab_bar_bg:        rgb(20, 20, 32),
            tab_active_bg:     rgb(30, 30, 46),
            tab_hover_bg:      rgb(35, 35, 52),
            status_bg:         rgb(15, 15, 24),

            border:            rgb(50, 50, 72),
            border_light:      rgb(65, 65, 88),

            text:              rgb(210, 220, 250),
            text_dim:          rgb(120, 125, 150),
            text_muted:        rgb(75, 78, 100),

            accent:            rgb(140, 185, 255),
            accent_hover:      rgb(110, 165, 235),
            accent_bg:         rgb(140, 185, 255),

            selection:         rgb(75, 78, 110),
            selection_bg:      rgba(140, 185, 255, 45),
            current_line:      rgba(45, 48, 70, 110),
            matching_bracket:  rgb(250, 210, 100),
            cursor:            rgb(250, 228, 224),

            hover_bg:          rgb(45, 48, 68),
            active_bg:         rgb(45, 48, 70),

            line_number:       rgb(65, 68, 92),
            line_number_active:rgb(120, 125, 150),
            gutter_bg:         rgb(20, 20, 32),

            scrollbar_bg:      rgb(20, 20, 32),
            scrollbar_thumb:   rgb(55, 58, 78),

            syntax_keyword:    rgb(175, 185, 255),
            syntax_string:     rgb(155, 230, 150),
            syntax_comment:    rgb(95, 100, 130),
            syntax_number:     rgb(255, 185, 135),
            syntax_type:       rgb(240, 195, 235),
            syntax_function:   rgb(140, 185, 255),
            syntax_macro:      rgb(250, 230, 170),
            syntax_attribute:  rgb(250, 230, 170),
            syntax_lifetime:   rgb(245, 145, 170),
            syntax_punctuation:rgb(130, 135, 165),
            syntax_operator:   rgb(200, 170, 250),

            button_bg:         rgb(50, 52, 72),
            button_hover:      rgb(62, 65, 88),
            button_text:       rgb(210, 220, 250),
            input_bg:          rgb(32, 34, 50),
            input_border:      rgb(75, 78, 100),

            success:           rgb(155, 230, 150),
            warning:           rgb(250, 230, 170),
            error:             rgb(245, 145, 170),
        }
    }

    pub fn light() -> Self {
        Self {
            name: "Light",

            editor_bg:         rgb(255, 255, 255),
            sidebar_bg:        rgb(245, 245, 250),
            title_bar_bg:      rgb(240, 240, 246),
            tab_bar_bg:        rgb(245, 245, 250),
            tab_active_bg:     rgb(255, 255, 255),
            tab_hover_bg:      rgb(235, 235, 242),
            status_bg:         rgb(0, 122, 204),

            border:            rgb(215, 215, 222),
            border_light:      rgb(230, 230, 236),

            text:              rgb(40, 40, 48),
            text_dim:          rgb(115, 115, 125),
            text_muted:        rgb(165, 165, 175),

            accent:            rgb(0, 122, 204),
            accent_hover:      rgb(0, 100, 180),
            accent_bg:         rgb(0, 122, 204),

            selection:         rgb(170, 210, 250),
            selection_bg:      rgba(0, 122, 204, 35),
            current_line:      rgb(248, 248, 252),
            matching_bracket:  rgb(255, 200, 0),
            cursor:            rgb(40, 40, 48),

            hover_bg:          rgb(232, 232, 240),
            active_bg:         rgb(222, 222, 230),

            line_number:       rgb(175, 175, 182),
            line_number_active:rgb(115, 115, 125),
            gutter_bg:         rgb(245, 245, 250),

            scrollbar_bg:      rgb(245, 245, 250),
            scrollbar_thumb:   rgb(205, 205, 212),

            syntax_keyword:    rgb(175, 58, 235),
            syntax_string:     rgb(3, 148, 85),
            syntax_comment:    rgb(145, 145, 155),
            syntax_number:     rgb(9, 134, 88),
            syntax_type:       rgb(0, 122, 204),
            syntax_function:   rgb(0, 122, 204),
            syntax_macro:      rgb(175, 58, 235),
            syntax_attribute:  rgb(175, 58, 235),
            syntax_lifetime:   rgb(211, 72, 53),
            syntax_punctuation:rgb(115, 115, 125),
            syntax_operator:   rgb(175, 58, 235),

            button_bg:         rgb(235, 235, 242),
            button_hover:      rgb(222, 222, 230),
            button_text:       rgb(40, 40, 48),
            input_bg:          rgb(255, 255, 255),
            input_border:      rgb(215, 215, 222),

            success:           rgb(3, 148, 85),
            warning:           rgb(204, 153, 0),
            error:             rgb(211, 72, 53),
        }
    }

    pub fn frame_with_border(&self, fill: Color32) -> egui::Frame {
        egui::Frame::NONE
            .fill(fill)
            .inner_margin(egui::Margin::same(8))
            .stroke(egui::Stroke::new(1.0_f32, self.border))
    }

    pub fn button_frame(&self, hovered: bool) -> egui::Frame {
        egui::Frame::NONE
            .fill(if hovered { self.button_hover } else { self.button_bg })
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(12, 5))
    }

    pub fn input_frame(&self) -> egui::Frame {
        egui::Frame::NONE
            .fill(self.input_bg)
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(10, 7))
            .stroke(egui::Stroke::new(1.0_f32, self.input_border))
    }
}

fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_premultiplied(r, g, b, a)
}

fn hex(hex: &str) -> Color32 {
    let hex = hex.trim_start_matches('#');
    match hex.len() {
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(255);
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(255);
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(255);
            Color32::from_rgb(r, g, b)
        }
        8 => {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(255);
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(255);
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(255);
            let a = u8::from_str_radix(&hex[6..8], 16).unwrap_or(255);
            Color32::from_rgba_premultiplied(r, g, b, a)
        }
        _ => Color32::WHITE,
    }
}

fn with_alpha(hex_color: &str, alpha: u8) -> Color32 {
    let c = hex(hex_color);
    Color32::from_rgba_premultiplied(c.r(), c.g(), c.b(), alpha)
}

fn lighten(hex_color: &str) -> Color32 {
    let c = hex(hex_color);
    let f = |v: u8| (v as f32 * 1.3).min(255.0) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

fn darken(hex_color: &str) -> Color32 {
    let c = hex(hex_color);
    let f = |v: u8| (v as f32 * 0.8) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

fn hover_color(hex_color: &str) -> Color32 {
    let c = hex(hex_color);
    let f = |v: u8| (v as f32 + 15.0).min(255.0) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}
