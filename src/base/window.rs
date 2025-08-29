use egui::{Id, Context, Ui, Pos2, Vec2};
use anyhow::{Result, Error};
use serde::{Serialize, Deserialize};
use serde_json;
use eframe::Frame;
use crate::ui::menu::MenuNode;
use crate::base::serializable::Serializable;

#[derive(Serialize, Deserialize, Clone)]
pub struct WindowState {
    pub id: Id,
    pub disabled: bool,
    pub has_focus: bool,
    pub title: String,
    #[serde(skip)]
    pub position: Option<Pos2>,
    #[serde(skip)]
    pub size: Option<Vec2>,
    #[serde(skip)]
    pub minimized: bool,
}

impl Serializable for WindowState {
    fn to_json(&self) -> Result<String> {
        serde_json::to_string(self).map_err(|e| Error::new(e))
    }
    fn from_json(&mut self, json: &str) -> Result<()> {
        *self = serde_json::from_str(json).map_err(|e| Error::new(e))?;
        Ok(())
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
pub enum CommandId {
    NewWindow,
    Exit,
    Tile,
    Cascade,
    About,
    Custom(u32),
}

pub trait WindowTrait {
    fn get_id(&self) -> Id;
    fn get_state(&self) -> &WindowState;
    fn set_state(&mut self, state: WindowState);
    fn get_state_json(&self, ctx: &Context) -> Result<String> {
        let mut state = self.get_state().clone();
        ctx.memory_mut(|mem| {
            let key = format!("window_state_{:?}", state.id);
            if let Some(saved_state) = mem.data.get_temp::<WindowState>(Id::new(&key)) {
                state.position = saved_state.position;
                state.size = saved_state.size;
                state.minimized = saved_state.minimized;
            }
        });
        state.to_json()
    }
    fn set_state_json(&mut self, ctx: &Context, json: &str) -> Result<()> {
        let mut state = self.get_state().clone();
        state.from_json(json)?;
        ctx.memory_mut(|mem| {
            let key = format!("window_state_{:?}", state.id);
            mem.data.insert_temp(Id::new(key), state.clone());
        });
        self.set_state(state);
        Ok(())
    }
    fn get_menu_json(&self) -> Result<Option<String>>;
    fn set_menu_json(&mut self, json: &str) -> Result<()>;
    fn render(&mut self, ctx: &Context, ui: &mut Ui, frame: &mut Frame);
    fn command(&mut self, ctx: &Context, cmd: CommandId, param: Option<&str>, frame: &mut Frame) -> Result<bool>;
    fn get_custom_menu(&self) -> Option<MenuNode> {
        None
    }
}