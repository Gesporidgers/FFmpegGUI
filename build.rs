use std::{env};
fn main() {
    let config = slint_build::CompilerConfiguration::new();
    if let Ok(_) = env::var("CARGO_CFG_UNIX") {
        let _ = config.clone().with_style("cosmic".into());
    }
    else {
        let _ = config.clone().with_style("native".into());
    }
    slint_build::compile_with_config("ui/app-window.slint",config).expect("Slint build failed");
}
