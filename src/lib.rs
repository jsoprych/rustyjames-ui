pub mod app;
pub mod base;
pub mod ui;
pub mod resources;

pub use app::mdi::MdiApp;
pub use app::sdi::SdiApp;
pub use base::window::{WindowTrait, WindowState, CommandId};
pub use ui::menu::MenuNode;
pub use ui::panel::{PanelTrait, TextPanel, AboutPanel};
pub use resources::provider::{ResourceProvider, HardCodedJsonResourceProvider};
