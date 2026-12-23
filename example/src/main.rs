fn main() {
    cfg_select! {
        target_os = "wasi" => {}
        _ => {
            #[cfg(target_family = "wasm")]
            maui_platform::web_init();
            material_ui_example::configure(maui_platform::application())
                .with_quit_mode(maui::QuitMode::LastWindowClosed)
                .run(material_ui_example::launch);
        }
    }
}
