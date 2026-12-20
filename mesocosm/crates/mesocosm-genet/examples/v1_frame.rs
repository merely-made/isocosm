#[path = "v1_frame/app.rs"]
mod app;
#[path = "v1_frame/gpu.rs"]
mod gpu;
#[path = "v1_frame/receipt.rs"]
mod receipt;

fn main() {
    #[cfg(target_arch = "wasm32")]
    console_error_panic_hook::set_once();

    if let Err(error) = app::run() {
        #[cfg(not(target_arch = "wasm32"))]
        eprintln!("{error}");
        #[cfg(target_arch = "wasm32")]
        app::publish_error(&error.to_string());
    }
}
