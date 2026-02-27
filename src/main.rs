use druid::widget::{Flex, Image, Label};
use druid::{AppLauncher, Data, Env, FileDialogOptions, ImageBuf, Lens, Menu, MenuItem, PlatformError, Widget, WindowDesc, WidgetExt};

// bring in the `image` crate for decoding files; alias to avoid name collision
use image as img_crate;
use std::sync::Arc;

#[derive(Clone, Data, Lens)]
struct AppState {
    // keep an empty buffer when no image is loaded; simplifies widget wiring
    image: ImageBuf,
}

fn build_menu() -> Menu<AppState> {
    let open = MenuItem::new("Open").on_activate(|ctx, _data, _env| {
        let options = FileDialogOptions::new()
            .allowed_types(vec![
                druid::FileSpec::new("Image", &[
                    "png", "jpg", "jpeg", "bmp", "gif",
                ]),
            ])
            .default_type(druid::FileSpec::new("Image", &[
                "png", "jpg", "jpeg", "bmp", "gif",
            ]));
        ctx.submit_command(druid::commands::SHOW_OPEN_PANEL.with(options));
    });

    Menu::new("")
        .entry(Menu::new("File").entry(open))
}

fn build_root_widget() -> impl Widget<AppState> {
    Flex::column()
        .with_child(
            Label::new(|data: &AppState, _env: &Env| {
                if data.image.width() == 0 || data.image.height() == 0 {
                    "No image loaded. Use File -> Open.".to_string()
                } else {
                    "".to_string()
                }
            })
            .padding(5.0),
        )
        .with_flex_child(
            Image::new(ImageBuf::empty())
                .expand()
                .lens(AppState::image),
            1.0,
        )
}

struct Delegate;

impl druid::AppDelegate<AppState> for Delegate {
    fn command(
        &mut self,
        _ctx: &mut druid::DelegateCtx,
        _target: druid::Target,
        cmd: &druid::Command,
        data: &mut AppState,
        _env: &Env,
    ) -> druid::Handled {
        if cmd.is(druid::commands::OPEN_FILE) {
            if let Some(file_info) = cmd.get(druid::commands::OPEN_FILE) {
                if let Some(image) = try_load_image(&file_info.path) {
                    data.image = image;
                    // update happens automatically when data changes
                }
            }
            return druid::Handled::Yes;
        }
        druid::Handled::No
    }
}

/// Attempts to read an image from disk and return an `ImageBuf`.
///
/// Returns `None` if the file can't be read or isn't a valid image.
fn try_load_image(path: &std::path::Path) -> Option<ImageBuf> {
    // use the `image` crate to decode into RGBA8 and then wrap
    if let Ok(dynimg) = img_crate::open(path) {
        let rgba: img_crate::RgbaImage = dynimg.to_rgba8();
        let (width, height) = (rgba.width() as usize, rgba.height() as usize);
        let pixels: Arc<[u8]> = Arc::from(rgba.into_raw());
        Some(ImageBuf::from_raw(
            pixels,
            druid::piet::ImageFormat::RgbaSeparate,
            width,
            height,
        ))
    } else {
        None
    }
}

fn main() -> Result<(), PlatformError> {
    let window = WindowDesc::new(build_root_widget())
        .title("Image Viewer")
        .menu(|_, _, _| build_menu());
    let data = AppState { image: ImageBuf::empty() };
    AppLauncher::with_window(window)
        .delegate(Delegate)
        .log_to_console()
        .launch(data)
}

// --------------------------------------------------
// Unit tests
// --------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;

    // A tiny 1x1 PNG pixel (transparent)
    const PIXEL_PNG: &[u8] = &[
        0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A,
        0x00, 0x00, 0x00, 0x0D, b'I', b'H', b'D', b'R',
        0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01,
        0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
        0x89, 0x00, 0x00, 0x00, 0x0A, b'I', b'D', b'A',
        0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
        0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00,
        0x00, 0x00, 0x00, b'I', b'E', b'N', b'D', 0xAE,
        0x42, 0x60, 0x82,
    ];

    #[test]
    fn try_load_valid_image() {
        let mut tmp = std::env::temp_dir();
        tmp.push("test_pixel.png");
        let mut f = File::create(&tmp).unwrap();
        f.write_all(PIXEL_PNG).unwrap();
        drop(f);
        assert!(try_load_image(&tmp).is_some());
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn try_load_nonexistent() {
        let mut tmp = std::env::temp_dir();
        tmp.push("no_such_image.png");
        assert!(try_load_image(&tmp).is_none());
    }
}
