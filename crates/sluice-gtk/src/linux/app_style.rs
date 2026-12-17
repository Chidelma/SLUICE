use gtk::{CssProvider, gdk};

pub struct AppStyle;

impl AppStyle {
    pub const BANNER: &'static str = "sluice-banner";
    pub const ROW: &'static str = "sluice-row";
    pub const NAME: &'static str = "sluice-name";
    pub const DIM: &'static str = "dim-label";
    pub const CAPTION: &'static str = "caption";
    pub const TITLE: &'static str = "title-2";
    const PRIORITY: u32 = gtk::STYLE_PROVIDER_PRIORITY_APPLICATION;
    const RULES: &'static str = "
        .sluice-banner { background-color: alpha(@warning_color, 0.15); padding: 8px 12px; }
        .sluice-row { padding: 10px 12px; }
        .sluice-name { font-weight: 600; }
        .sluice-calm { color: @success_color; }
        .sluice-busy { color: @accent_color; }
        .sluice-quiet { opacity: 0.7; }
        .sluice-warning { color: @warning_color; }
    ";

    pub fn install() {
        let provider = CssProvider::new();
        provider.load_from_data(Self::RULES);
        Self::add_to_display(&provider);
    }

    fn add_to_display(provider: &CssProvider) {
        if let Some(display) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(&display, provider, Self::PRIORITY);
        }
    }
}
