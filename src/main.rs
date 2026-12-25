fn main() {
    #[cfg(target_arch = "wasm32")]
    {
        console_error_panic_hook::set_once();
        anoir::app::mount();
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        eprintln!("anoir собирается в WebAssembly командой `trunk build --release`.");
    }
}
