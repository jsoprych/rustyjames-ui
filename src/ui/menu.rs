use serde::{Serialize, Deserialize};
use egui::Ui;
use anyhow::{Result, Error};
use serde_json;
use crate::base::window::CommandId;
use crate::base::serializable::Serializable;

#[derive(Serialize, Deserialize, Clone)]
pub enum MenuNode {
    Item { command: CommandId, label: String, shortcut: Option<String> },
    Submenu { label: String, items: Vec<MenuNode> },
}

impl MenuNode {
    pub fn render(&self, ui: &mut Ui, command_handler: &mut dyn FnMut(CommandId)) {
        match self {
            MenuNode::Item { command, label, shortcut } => {
                let button = if let Some(shortcut) = shortcut {
                    ui.button(format!("{} ({})", label, shortcut))
                } else {
                    ui.button(label)
                };
                if button.clicked() {
                    command_handler(*command);
                }
            }
            MenuNode::Submenu { label, items } => {
                ui.menu_button(label, |ui| {
                    for item in items {
                        item.render(ui, command_handler);
                    }
                });
            }
        }
    }

    pub fn get_title(&self) -> Option<&str> {
        match self {
            MenuNode::Submenu { label, .. } => Some(label),
            _ => None,
        }
    }

    pub fn get_commands(&self, commands: &mut Vec<CommandId>) {
        match self {
            MenuNode::Item { command, .. } => commands.push(*command),
            MenuNode::Submenu { items, .. } => {
                for item in items {
                    item.get_commands(commands);
                }
            }
        }
    }
}

impl Serializable for MenuNode {
    fn to_json(&self) -> Result<String> {
        serde_json::to_string(self).map_err(|e| Error::new(e))
    }

    fn from_json(&mut self, json: &str) -> Result<()> {
        *self = serde_json::from_str(json).map_err(|e| Error::new(e))?;
        Ok(())
    }
}