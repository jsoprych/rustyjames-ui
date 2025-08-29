use anyhow::Result;
use crate::ui::menu::MenuNode;
use crate::base::serializable::Serializable;

pub trait ResourceProvider {
    fn load_menu(&self, id: &str) -> Result<Option<MenuNode>>;
    fn save_menu(&self, id: &str, menu: &MenuNode) -> Result<()>;
}

pub struct HardCodedJsonResourceProvider;

impl HardCodedJsonResourceProvider {
    const DEFAULT_MENU: &str = include_str!("../assets/menu.json");
}

impl ResourceProvider for HardCodedJsonResourceProvider {
    fn load_menu(&self, id: &str) -> Result<Option<MenuNode>> {
        if id == "default" {
            let mut menu = MenuNode::Submenu {
                label: "Root".to_string(),
                items: vec![],
            };
            menu.from_json(Self::DEFAULT_MENU)?;
            Ok(Some(menu))
        } else {
            Ok(None)
        }
    }

    fn save_menu(&self, _id: &str, _menu: &MenuNode) -> Result<()> {
        Ok(())
    }
}