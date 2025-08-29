# Rustyjames UI

A Rust-based graphical user interface (GUI) application using the `eframe` and `egui` libraries, designed to provide a Multiple Document Interface (MDI) and Single Document Interface (SDI) framework. This project aims to create a retro-style UI with customizable window management.

## Overview

- **Language**: Rust
- **Framework**: `eframe` (version 0.28.1) with `egui`
- **Features**: 
  - MDI with child windows
  - SDI with a single window
  - Menu-driven interface (File, Window, Help)
  - Basic window creation and exit functionality
- **Status**: Under active development

## Prerequisites

- **Rust**: Install via [rustup](https://rustup.rs/) (recommended version: 1.80 or later)
- **Dependencies**: 
  - `libgtk-3-dev` (for Linux graphical support)
  - A graphical environment (X11 or Wayland)

## Installation

1. Clone the repository:
   ```bash
   git clone https://github.com/yourusername/rustyjames-ui.git
   cd rustyjames-ui

Install dependencies (on Debian-based systems like Ubuntu):
bashsudo apt-get update
sudo apt-get install libgtk-3-dev

Build the project:
bashcargo build --verbose


Usage
Running the Examples

MDI Example:
bashcargo run --example MDIApp

Opens a window (800x600) with a light gray background.
Use the File > New Window menu to create child windows (gray background).
Exit closes the application.


SDI Example:
bashcargo run --example SDIApp

Opens a single window (400x300) with a gray background.
Exit closes the application.



Known Issues

Black selections in the UI due to default egui highlight colors.
Tiling, cascading, and child window resizing are not yet implemented.
Future enhancements planned (see TODOs).

Project Structure

src/app/: Contains MDI (mdi.rs) and SDI (sdi.rs) implementations.
src/base/: Core window and serialization logic.
src/ui/: UI components like panels and menus.
src/resources/: Resource providers (e.g., provider.rs).
examples/: Example applications (MDIApp, SDIApp).
Cargo.toml: Project configuration and dependencies.

TODOs

Fix black selections in UI (adjust egui visuals).
Implement tiling and cascading window layouts.
Add child window resizing support.
Enhance menu functionality (e.g., save, load).
Add retro font support for Windows 95 aesthetic.

Contributing

Fork the repository.
Create a feature branch (git checkout -b feature-name).
Commit changes (git commit -m "Add feature-name").
Push to the branch (git push origin feature-name).
Open a Pull Request.

License
MIT

Contact

Author: John Soprych
Email: johnsoprych@gmail.com
Issues: Report bugs or suggest features via GitHub Issues.

Acknowledgments

Built with eframe and egui by Emil Ernerfeldt.
Inspired by retro Windows 95 UI design.