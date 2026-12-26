use ldtray::{Event, Icon, Tray, TrayConfig};

// Temporary, taken from the examples
#[allow(arithmetic_side_effects)]
fn icon() -> ldtray::Result<Icon> {
    let side: u32 = 16;
    let edge = 5;
    let offset = 10;
    let mut rgba = Vec::new();
    for i in 0..side {
        for j in 0..side {
            let color = if i + j < edge || i + j > side * 2 - edge - 1 {
                &[0, 0, 0, 0]
            } else if i + j < offset || i + j > side * 2 - offset - 1 || i == j {
                &[168, 165, 255, 255]
            } else {
                &[238, 238, 238, 255]
            };
            rgba.extend_from_slice(color);
        }
    }
    Icon::from_rgba(side, side, rgba)
}

pub fn try_tray() -> Result<(), ()> {
    let icon = icon().map_err(|_| ())?;
    let Ok(tray) = Tray::new(TrayConfig::new(icon).tooltip("zabeleži i ponovi")) else {
        return Err(());
    };

    let handle = tray.handle();
    tray.run(move |event| match event {
        Event::LeftClick => {
            let _ = webbrowser::open("http://localhost:4444");
        }
        Event::RightClick => {
            let _ = handle.quit();
        }
        _ => (),
    })
    .map_err(|_| ())
}
