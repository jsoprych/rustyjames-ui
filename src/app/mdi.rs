use anyhow::Result;
use egui::{Context, Id, Ui, Pos2, Vec2, ViewportCommand, Color32};
use std::collections::HashMap;
use eframe::Frame;
use crate::base::serializable::Serializable;
use crate::base::window::{WindowTrait, WindowState, CommandId};
use crate::ui::menu::MenuNode;
use crate::ui::panel::{PanelTrait, AboutPanel, TextPanel};
use crate::resources::provider::{ResourceProvider, HardCodedJsonResourceProvider};

pub struct MdiChild {
    id: Id,
    state: WindowState,
    panels: Vec<Box<dyn PanelTrait>>,
    on_focus: Option<Box<dyn Fn()>>,
    on_lost_focus: Option<Box<dyn Fn()>>,
    menu: Option<MenuNode>,
}

impl MdiChild {
    pub fn new(id: Id) -> Self {
        let mut panels: Vec<Box<dyn PanelTrait>> = Vec::new();
        panels.push(Box::new(TextPanel::new("Sample child window content".to_string())));
        Self {
            id,
            state: WindowState {
                id,
                disabled: false,
                has_focus: false,
                title: "Child Window".to_string(),
                position: None,
                size: None,
                minimized: false,
            },
            panels,
            on_focus: None,
            on_lost_focus: None,
            menu: None,
        }
    }
}

impl WindowTrait for MdiChild {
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
            label: "Child".to_string(),
            items: vec![],
        });
        menu.from_json(json)?;
        self.menu = Some(menu);
        Ok(())
    }

    fn render(&mut self, _ctx: &Context, ui: &mut Ui, _frame: &mut Frame) {
        for panel in &mut self.panels {
            panel.render(ui);
        }
    }

    fn command(&mut self, _ctx: &Context, _cmd: CommandId, _param: Option<&str>, _frame: &mut Frame) -> Result<bool> {
        Ok(false)
    }

    fn get_custom_menu(&self) -> Option<MenuNode> {
        self.menu.clone()
    }
}

pub struct MdiApp {
    id: Id,
    state: WindowState,
    menu: Option<MenuNode>,
    children: Vec<Id>,
    child_map: HashMap<Id, MdiChild>,
    focused_child: Option<Id>,
    about_panel: AboutPanel,
}

impl MdiApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let id = Id::new("mdi_parent");
        let mut app = Self {
            id,
            state: WindowState {
                id,
                disabled: false,
                has_focus: true,
                title: "Rustyjames UI MDI".to_string(),
                position: None,
                size: None,
                minimized: false,
            },
            menu: None,
            children: Vec::new(),
            child_map: HashMap::new(),
            focused_child: None,
            about_panel: AboutPanel::new(),
        };
        cc.egui_ctx.set_visuals(egui::Visuals {
            dark_mode: false,
            override_text_color: Some(Color32::BLACK),
            panel_fill: Color32::from_rgb(240, 240, 240), // Light gray background for the application
            window_fill: Color32::from_rgb(220, 220, 220), // Gray background for child windows
            ..Default::default()
        });
        let provider = HardCodedJsonResourceProvider;
        if let Ok(Some(menu)) = provider.load_menu("default") {
            app.set_menu_json(&menu.to_json().expect("Menu serialization failed")).expect("Menu deserialization failed");
        }
        app
    }

    pub fn add_child(&mut self, mut child: MdiChild) {
        let id = child.get_id();
        self.children.push(id);
        let mut state = child.get_state().clone();
        state.title = format!("Child {}", self.children.len());
        child.set_state(state);
        self.child_map.insert(id, child);
    }

    pub fn set_focus(&mut self, id: Id) {
        if let Some(old_id) = self.focused_child.take() {
            if let Some(child) = self.child_map.get_mut(&old_id) {
                let mut state = child.get_state().clone();
                state.has_focus = false;
                child.set_state(state);
                if let Some(callback) = &child.on_lost_focus {
                    callback();
                }
            }
        }
        if let Some(child) = self.child_map.get_mut(&id) {
            let mut state = child.get_state().clone();
            state.has_focus = true;
            child.set_state(state);
            if let Some(callback) = &child.on_focus {
                callback();
            }
        }
        self.focused_child = Some(id);
    }

    pub fn tile(&mut self, ctx: &Context) {
        let area = ctx.available_rect();
        for (i, id) in self.children.iter().enumerate() {
            if let Some(child) = self.child_map.get_mut(id) {
                let mut state = child.get_state().clone();
                state.position = Some(Pos2::new(i as f32 * 100.0, 0.0));
                state.size = Some(Vec2::new(area.width() / self.children.len() as f32, area.height()));
                ctx.memory_mut(|mem| {
                    let key = format!("window_state_{:?}", state.id);
                    mem.data.insert_temp(Id::new(key), state.clone());
                });
                child.set_state(state);
            }
        }
    }

    pub fn cascade(&mut self, ctx: &Context) {
        let area = ctx.available_rect();
        for (i, id) in self.children.iter().enumerate() {
            if let Some(child) = self.child_map.get_mut(id) {
                let mut state = child.get_state().clone();
                state.position = Some(Pos2::new(area.min.x + i as f32 * 20.0, area.min.y + i as f32 * 20.0));
                state.size = Some(Vec2::new(400.0, 300.0));
                ctx.memory_mut(|mem| {
                    let key = format!("window_state_{:?}", state.id);
                    mem.data.insert_temp(Id::new(key), state.clone());
                });
                child.set_state(state);
            }
        }
    }
}

impl eframe::App for MdiApp {
    fn update(&mut self, ctx: &Context, frame: &mut Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            self.render(ctx, ui, frame);
        });
    }
}

impl WindowTrait for MdiApp {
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
        let focused_child_menu = self.focused_child.and_then(|id| self.child_map.get(&id).and_then(|child| child.get_custom_menu()));
        egui::menu::bar(ui, |ui| {
            if let Some(menu) = &menu {
                menu.render(ui, &mut |cmd| {
                    let _ = self.command(ctx, cmd, None, frame);
                });
            }
            if let Some(menu) = focused_child_menu {
                menu.render(ui, &mut |cmd| {
                    let _ = self.command(ctx, cmd, None, frame);
                });
            }
        });

        let _client_rect = ctx.available_rect();
        for id in &self.children {
            if let Some(child) = self.child_map.get_mut(id) {
                let state = child.get_state();
                let key = format!("window_state_{:?}", state.id);
                let saved_state: WindowState = ctx.memory(|mem| mem.data.get_temp(Id::new(&key)).unwrap_or(state.clone()));
                if !saved_state.minimized {
                    egui::Window::new(&state.title)
                        .id(*id)
                        .enabled(!saved_state.disabled)
                        .default_pos(saved_state.position.unwrap_or_default())
                        .default_size(saved_state.size.unwrap_or(Vec2::new(400.0, 300.0)))
                        .show(ctx, |ui| {
                            let mut style = egui::Style::clone(&*ctx.style()); // Create a new Style instance
                            style.visuals.window_fill = Color32::from_rgb(220, 220, 220); // Set gray child window background
                            ui.set_style(style);
                            child.render(ctx, ui, frame);
                        });
                }
            }
        }
        self.about_panel.render(ui);
    }

    fn command(&mut self, ctx: &Context, cmd: CommandId, _param: Option<&str>, _frame: &mut Frame) -> Result<bool> {
        match cmd {
            CommandId::NewWindow => {
                self.add_child(MdiChild::new(Id::new(format!("child_{}", self.children.len() + 1))));
                Ok(true)
            }
            CommandId::Exit => {
                ctx.send_viewport_cmd(ViewportCommand::Close);
                Ok(true)
            }
            CommandId::Tile => {
                self.tile(ctx);
                Ok(true)
            }
            CommandId::Cascade => {
                self.cascade(ctx);
                Ok(true)
            }
            CommandId::About => {
                self.about_panel.open();
                Ok(true)
            }
            CommandId::Custom(_) => Ok(false),
        }
    }

    fn get_custom_menu(&self) -> Option<MenuNode> {
        self.menu.clone()
    }
}