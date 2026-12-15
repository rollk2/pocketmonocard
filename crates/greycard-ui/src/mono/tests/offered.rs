//! Where the camera window is offered: in the build that compiles the import
//! from a camera, and nowhere else. The recipe book is in every mono build,
//! behind the Camera button.

use slint::platform::Key;

use super::*;

const ITEM: &str = "From the camera...";
const CAMERA: &str = "Camera...";

/// The pane's menu of the ways in.
fn open_menu(app: &App) {
    app.set_grid_open(true);
    settle(app);
    let (at, size) = labeled(app, "Import...");
    crate::testing::click(app, at.x + size.width / 2.0, at.y + size.height / 2.0);
    assert!(app.get_menu_up(), "the menu opened");
    settle(app);
}

/// Import... is the camera window where its import is compiled: of a
/// camera, a card, or a folder. A build without it, and the stock one,
/// keep the menu and the sheet.
#[test]
fn import_opens_the_camera_window_where_its_import_is_compiled() {
    let (app, _state) = open();
    let asked = Rc::new(Cell::new((0, 0)));
    let a = asked.clone();
    app.on_import_asked(move || a.set((a.get().0 + 1, a.get().1)));
    let a = asked.clone();
    let mono = app.global::<Mono>();
    mono.on_camera_asked(move || a.set((a.get().0, a.get().1 + 1)));

    assert_eq!(count_labeled(&app, CAMERA), 1);
    if cfg!(mono_usb) {
        app.set_grid_open(true);
        settle(&app);
        let (at, size) = labeled(&app, "Import...");
        crate::testing::click(&app, at.x + size.width / 2.0, at.y + size.height / 2.0);
        assert!(!app.get_menu_up(), "no menu");
        assert_eq!(asked.get(), (0, 1));
    } else {
        open_menu(&app);
        assert_eq!(count_labeled(&app, ITEM), 0);
        assert_eq!(count_labeled(&app, "From a card or folder..."), 1);
        // The recipe book is not a way in: the Camera button has it.
        assert_eq!(count_labeled(&app, "Recipes..."), 0);
        press(&app, Key::DownArrow);
        press(&app, Key::Return);
        settle(&app);
        assert_eq!(asked.get(), (1, 0));
    }

    // The test's window has the stock panels, then a frame of none.
    let mono = window(2);
    let (_state, _worker) = state_for(&mono, folder(2));
    mono.window()
        .set_size(slint::LogicalSize::new(1500.0, 950.0));
    open_menu(&mono);
    assert_eq!(count_labeled(&mono, ITEM), 0, "stock");
    assert_eq!(count_labeled(&mono, CAMERA), 0, "stock");
    assert_eq!(count_labeled(&mono, "From a card or folder..."), 1);
}

#[test]
fn the_popup_setting_is_on_the_library_page() {
    let (one, dir) = looks_of("mono-camera-popup");
    let (app, _state) = open();
    let mono = app.global::<Mono>();
    app.window()
        .set_size(slint::LogicalSize::new(1500.0, 6000.0));
    app.set_settings_category("Library".into());
    app.invoke_settings_asked();
    settle(&app);
    let label = mono.get_camera_popup_label();
    // A card opens the import in every build, so the setting is offered
    // where the camera window is not compiled too.
    assert_eq!(count_labeled(&app, &label), 1);
    click_switch(&app, &label);
    assert!(!mono.get_camera_popup());
    assert!(!crate::settings::Settings::load().mono_camera_popup);
    looks_done(&dir);
    drop(one);
}

/// The Camera button opens the CAMERA window from any view, and its tabs
/// go from one to the other with one of them open at a time.
#[test]
fn the_camera_button_opens_the_window_and_its_tabs_swap() {
    let (app, _state) = open();
    let mono = app.global::<Mono>();
    let asked = Rc::new(Cell::new(0));
    let a = asked.clone();
    mono.on_camera_asked(move || a.set(a.get() + 1));
    let recipes = app.global::<crate::RecipeView>();
    for grid in [true, false] {
        app.set_grid_open(grid);
        settle(&app);
        assert_eq!(count_labeled(&app, CAMERA), 1, "grid {grid}");
    }
    let (at, size) = labeled(&app, CAMERA);
    crate::testing::click(&app, at.x + size.width / 2.0, at.y + size.height / 2.0);
    settle(&app);
    if cfg!(mono_usb) {
        assert_eq!(asked.get(), 1);
    } else {
        assert!(recipes.get_open());
    }
    app.invoke_camera_show("Recipes".into());
    assert!(recipes.get_open() && !mono.get_modes_open());
    app.invoke_camera_show("Modes".into());
    assert!(!recipes.get_open() && mono.get_modes_open());
    assert!(app.invoke_sheet_open());
    settle(&app);
    press(&app, Key::Escape);
    assert!(!mono.get_modes_open() && !app.invoke_sheet_open());
}
