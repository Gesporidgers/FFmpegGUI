// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{error::Error, thread};

use slint::SharedString;

mod downloader;
mod converter;

slint::include_modules!();

fn main() -> Result<(), Box<dyn Error>> {
    let ui = AppWindow::new()?;

    let ui_handle = ui.as_weak();
    ui.on_download(move |url: SharedString, mode| {
        let Some(ui) = ui_handle.upgrade() else { return };

        let type_tuple = match mode {
            0 => ("Видеофайлы", &["mp4"]),
            1 => ("Аудиофайлы", &["m4a"]),
            _ => {
                ui.set_is_working(false);
                rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("Ошибка")
                .set_description("Неизвестный тип контента")
                .set_buttons(rfd::MessageButtons::Ok).show();
                return;
            }
        };
        let file_path = rfd::FileDialog::new()
            .set_title("Сохранить файл")
            .add_filter(type_tuple.0, type_tuple.1)
            .save_file();

        if let Some(path) = file_path {
            ui.set_is_working(true);
            let ui_handle = ui_handle.clone();
            let url = url.clone();
            let path = path.to_string_lossy().into_owned();
            thread::spawn(move || {
                let result = downloader::download(&url, &path);

                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = ui_handle.upgrade() else { return };
                    ui.set_is_working(false);
                    match result {
                        Ok(status) if status.success() => ui.set_is_success(true),
                        Ok(status) => {
                            rfd::MessageDialog::new()
                            .set_level(rfd::MessageLevel::Error)
                            .set_title("Ошибка FFmpeg")
                            .set_description(format!("FFmpeg exited with {}", status))
                            .set_buttons(rfd::MessageButtons::Ok).show();
                        }
                        Err(err) => {
                            // ui.set_is_error(true);
                            rfd::MessageDialog::new()
                            .set_level(rfd::MessageLevel::Error)
                            .set_title("Ошибка")
                            .set_description(err.to_string())
                            .set_buttons(rfd::MessageButtons::Ok).show();
                        }
                    }
                });
            });
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_pick_file(move || {
        let Some(ui) = ui_handle.upgrade() else { return };
        let file_path = rfd::FileDialog::new()
            .set_title("Выберите файл")
            .pick_file();
        if let Some(path) = file_path {
            let path_str = path.to_str().unwrap_or_default();
            
            match converter::analyze_input(path_str) {
                Ok(converter::MediaType::Video) => {
                    ui.invoke_picked_video();
                    ui.set_file_path(path_str.into());
                }
                Ok(converter::MediaType::Audio) => {
                    ui.invoke_picked_audio();
                    ui.set_file_path(path_str.into());
                }
                Err(err) => {
                    rfd::MessageDialog::new()
                    .set_level(rfd::MessageLevel::Error)
                    .set_title("Ошибка")
                    .set_description(err)
                    .set_buttons(rfd::MessageButtons::Ok).show();
                }
            }
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_convert(move |_opt, _input_file| {
        let Some(_ui) = ui_handle.upgrade() else { return };
        let file_path = rfd::FileDialog::new()
            .set_title("Сохранить как")
            .save_file();
        if let Some(_path) = file_path {
            // TODO: запуск конвертации в фоне (см. закомментированный код в истории)
        }
    });

    ui.run()?;
    Ok(())
}
