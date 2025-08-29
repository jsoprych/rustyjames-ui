use eframe::Frame;
use egui::{Context, Id, Ui, ViewportCommand};
use crate::base::serializable::Serializable;
use crate::base::window::{WindowTrait, WindowState, CommandId};
use crate::ui::menu::MenuNode;
use crate::ui::panel::{PanelTrait, AboutPanel, TextPanel};
use crate::resources::provider::{ResourceProvider, HardCodedJsonResourceProvider};
use anyhow::Result;

pub struct SdiApp {
    id: Id,
    state: WindowState,
    menu: Option<MenuNode>,
    panels: Vec<Box<dyn PanelTrait>>,
    about_panel: AboutPanel,
}

impl SdiApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let id = Id::new("sdi_window");
        let mut app = Self {
            id,
            state: WindowState {
                id,
                disabled: false,
                has_focus: true,
                title: "Rustyjames UI SDI".to_string(),
                position: None,
                size: None,
                minimized: false,
            },
            menu: None,
            panels: vec![Box::new(TextPanel::new("Sample SDI window content".to_string()))],
            about_panel: AboutPanel::new(),
        };
        cc.egui_ctx.set_visuals(egui::Visuals {
            dark_mode: false,
            override_text_color: Some(egui::Color32::BLACK),
            panel_fill: egui::Color32::from_rgb(192, 192, 192),
            ..Default::default()
        });
        let provider = HardCodedJsonResourceProvider;
        if let Ok(Some(menu)) = provider.load_menu("default") {
            app.set_menu_json(&menu.to_json().expect("Menu serialization failed")).expect("Menu deserialization failed");
        }
        app
    }
}

impl eframe::App for SdiApp {
    fn update(&mut self, ctx: &Context, frame: &mut Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            self.render(ctx, ui, frame);
        });
    }
}

impl WindowTrait for SdiApp {
    fn get_id(&self) -> Id {
        self.id
    }

    fn get_state(&self) -> &WindowState {
        &self.state
    }

    fn set_state(&mut self, state: WindowState) {
        self.state = state;
    }

    fn get_menu_json(&self) -> Result<Option<String>> {
        Ok(self.menu.as_ref().map(|menu| menu.to_json()).transpose()?)
    }

    fn set_menu_json(&mut self, json: &str) -> Result<()> {
        let mut menu = self.menu.take().unwrap_or(MenuNode::Submenu {
            label: "Root".to_string(),
            items: vec![],
        });
        menu.from_json(json)?;
        self.menu = Some(menu);
        Ok(())
    }

    fn render(&mut self, ctx: &Context, ui: &mut Ui, frame: &mut Frame) {
        let menu = self.menu.clone();
        egui::menu::bar(ui, |ui| {
            if let Some(menu) = menu {
                menu.render(ui, &mut |cmd| {
                    let _ = self.command(ctx, cmd, None, frame);
                });
            }
        });
        for panel in &mut self.panels {
            panel.render(ui);
        }
        self.about_panel.render(ui);
    }

    fn command(&mut self, ctx: &Context, cmd: CommandId, _param: Option<&str>, _frame: &mut Frame) -> Result<bool> {
        match cmd {
            CommandId::Exit => {
                ctx.send_viewport_cmd(ViewportCommand::Close);
                Ok(true)
            }
            CommandId::About => {
                self.about_panel.open();
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn get_custom_menu(&self) -> Option<MenuNode> {
        self.menu.clone()
    }
}