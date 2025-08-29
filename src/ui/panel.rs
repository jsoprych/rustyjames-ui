use egui::Ui;

pub trait PanelTrait {
    fn render(&mut self, ui: &mut Ui);
}

pub struct TextPanel {
    text: String,
}

impl TextPanel {
    pub fn new(text: String) -> Self {
        Self { text }
    }
}

impl PanelTrait for TextPanel {
    fn render(&mut self, ui: &mut Ui) {
        ui.label(&self.text);
    }
}

pub struct AboutPanel {
    open: bool,
}

impl AboutPanel {
    pub fn new() -> Self {
        Self { open: false }
    }

    pub fn open(&mut self) {
        self.open = true;
    }
}

impl PanelTrait for AboutPanel {
    fn render(&mut self, ui: &mut Ui) {
        if self.open {
            egui::Window::new("About Rustyjames UI")
                .collapsible(false)
                .resizable(false)
                .default_pos([100.0, 100.0])
                .default_size([300.0, 200.0])
                .show(ui.ctx(), |ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading("Rustyjames UI");
                        ui.label("Version 0.1.0");
                        ui.label("A Windows 95-style MDI/SDI GUI library built with egui and Rust.");
                        ui.add_space(10.0);
                        if ui.button("OK").clicked() {
                            self.open = false;
                        }
                    });
                });
        }
    }
}
