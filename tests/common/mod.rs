//! Shared setup for UI integration tests.

use lz_ui::{
    AnyWindowHandle, AppContext as _, Bounds, Entity, Pixels, Size, TestAppContext, WindowBounds,
    WindowOptions, px,
};

use lasergraph_show_control::ui::{self, MainWindow};

pub const SMALL: Size<Pixels> = Size {
    width: px(640.),
    height: px(480.),
};

pub const LARGE: Size<Pixels> = Size {
    width: px(1920.),
    height: px(1080.),
};

/// Opens the main window at `window_size`, initialized like the application.
pub async fn open(
    cx: &mut TestAppContext,
    window_size: Size<Pixels>,
) -> (AnyWindowHandle, Entity<MainWindow>) {
    cx.update(|cx| {
        lz_ui::init(cx);
        ui::init(cx);
    });
    let (handle, view) = cx
        .update(|cx| {
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    Default::default(),
                    window_size,
                ))),
                ..ui::main_window_options(cx)
            };
            lz_ui::open_window(options, cx, |window, cx| {
                cx.new(|cx| MainWindow::new(window, cx))
            })
        })
        .await
        .expect("open the main window");
    (handle, view)
}
