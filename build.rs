use std::env;
fn main() {
    let platform = env::var("CARGO_CFG_UNIX").unwrap();
    let config = slint_build::CompilerConfiguration::new()
                .with_style(
                    if platform.is_empty() { "cosmic".into()}
                    else { "native".into() }
                );
    slint_build::compile_with_config("ui/app-window.slint",config).expect("Slint build failed");
}
