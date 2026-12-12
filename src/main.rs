#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use pokewish::App;

#[cfg(feature = "desktop")]
fn load_window_icon() -> Option<dioxus::desktop::tao::window::Icon> {
    let bytes = include_bytes!("../assets/icons/icon-256.png");
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .ok()?
        .into_rgba8();
    let (width, height) = img.dimensions();
    dioxus::desktop::tao::window::Icon::from_rgba(img.into_raw(), width, height).ok()
}

fn main() {
    #[cfg(feature = "desktop")]
    {
        use dioxus::desktop::{Config, LogicalSize, WindowBuilder};

        let mut window = WindowBuilder::new()
            .with_title("PokéWish — Virtual Pokémon Binder & Wishlist Studio")
            .with_inner_size(LogicalSize::new(1440.0, 920.0))
            .with_min_inner_size(LogicalSize::new(960.0, 640.0));

        if let Some(icon) = load_window_icon() {
            window = window.with_window_icon(Some(icon));
        }

        dioxus::LaunchBuilder::desktop()
            .with_cfg(Config::new().with_window(window).with_menu(None))
            .launch(App);
    }

    #[cfg(all(feature = "web", not(feature = "desktop")))]
    {
        dioxus::launch(App);
    }
}
