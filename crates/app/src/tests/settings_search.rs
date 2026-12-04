//! GPUI tests for the Settings search box (#400, `workspace/settings_panel/search.rs`).

use super::*;

/// A window on `C:\s`, a little shorter than the Files page, with Settings open.
fn settings_window(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\s", vec![file("a.txt", 1)]);
    let (ws, cx) = setup_workspace(cx, fs, r"C:\s");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\s"));
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(700.)));
    cx.dispatch_action(crate::workspace::OpenSettings);
    cx.run_until_parked();
    (ws, cx)
}

/// The search box as a screen reader finds it: whether it has the focus, and its text.
fn search_box(cx: &mut VisualTestContext) -> (bool, String) {
    screen::connect(cx);
    let screen = screen::Screen::read(cx);
    let name = t!("settings.find_setting");
    let input = screen
        .with_role("TextInput")
        .find(|n| n.label() == name)
        .expect("Settings shows its search box");
    let focused = screen.focused().is_some_and(|f| f.id() == input.id());
    let text = input
        .children()
        .into_iter()
        .find(|n| n.role() == "TextRun")
        .map_or_default(|n| n.value().to_owned());
    (focused, text)
}

fn in_box(cx: &mut VisualTestContext) -> bool {
    search_box(cx).0
}

fn typed(cx: &mut VisualTestContext) -> String {
    search_box(cx).1
}

/// Draws a few frames (the lit row scrolls into view on the frame after it is first drawn).
fn settle(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

/// Ctrl+F, then `query` typed into the box.
fn search(cx: &mut VisualTestContext, query: &str) -> Vec<(usize, String)> {
    cx.simulate_keystrokes("ctrl-f");
    cx.run_until_parked();
    assert!(in_box(cx), "Ctrl+F puts the cursor in the search box");
    cx.simulate_input(query);
    settle(cx);
    hits(cx)
}

/// The hits as a screen reader reads the list, in order: each one's page (its index) and title.
/// Each is read as "title, page".
fn hits(cx: &mut VisualTestContext) -> Vec<(usize, String)> {
    screen::connect(cx);
    let screen = screen::Screen::read(cx);
    let pages = page_names();
    let results = t!("a11y.results");
    let Some(list) = screen.nodes().find(|n| {
        n.label() == results && n.descendants().iter().any(|d| d.role() == "ListBoxOption")
    }) else {
        return Vec::new();
    };
    list.descendants()
        .into_iter()
        .filter(|n| n.role() == "ListBoxOption")
        .map(|n| {
            let label = n.label();
            #[cfg(feature = "plugins")]
            if let Some(title) = label.strip_suffix(", Test plugin") {
                return (7, title.to_owned());
            }
            pages
                .iter()
                .enumerate()
                .find_map(|(ix, page)| {
                    let title = label.strip_suffix(page.as_str())?.strip_suffix(", ")?;
                    Some((ix, title.to_owned()))
                })
                .unwrap_or_else(|| panic!("a hit names its page: {label:?}"))
        })
        .collect()
}

fn target(ws: &Entity<Workspace>, cx: &mut VisualTestContext) -> (usize, Option<String>) {
    read_settings(ws, cx, |p, _| p.search_target_for_test()).expect("Settings is open")
}

#[cfg(feature = "plugins")]
fn plugin_window(cx: &VisualTestContext) -> VisualTestContext {
    use crate::plugins::settings_page::PluginSettingsWindow;
    let handles: Vec<_> = cx
        .windows()
        .into_iter()
        .filter(|window| window.downcast::<PluginSettingsWindow>().is_some())
        .collect();
    assert_eq!(handles.len(), 1, "one separate plugin settings window");
    VisualTestContext::from_window(handles[0], cx)
}

#[cfg(feature = "plugins")]
#[gpui::test]
fn plugin_install_reviews_permissions_before_offering_restart(cx: &mut TestAppContext) {
    let (_, cx) = settings_window(cx);
    let id = "org.arke.test";
    let enabled = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let store = crate::settings::SettingsStore::global(cx);
            store
                .read(cx)
                .settings
                .plugins
                .entries
                .get(id)
                .is_some_and(|entry| entry.enabled)
        })
    };
    cx.update(|window, cx| {
        crate::plugins::install_test_settings(cx);
        let store = crate::settings::SettingsStore::global(cx);
        store.update(cx, |store, cx| {
            store.update(|settings| settings.plugins.enabled = true, cx);
        });
        let owner = window.window_handle();
        cx.defer(move |cx| crate::plugins::settings_page::after_install(id, owner, cx));
    });
    settle(cx);
    assert!(cx.debug_bounds("plugin-enable-review").is_some());
    assert!(cx.debug_bounds("plugin-restart-prompt").is_none());
    assert!(!enabled(cx));
    cx.simulate_keystrokes("tab enter");
    settle(cx);
    assert!(enabled(cx));
    assert!(cx.debug_bounds("plugin-restart-prompt").is_some());
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(enabled(cx));
    assert!(cx.debug_bounds("plugin-restart-prompt").is_none());
}

#[cfg(feature = "plugins")]
#[gpui::test]
fn plugin_options_can_be_found_and_changed_in_settings(cx: &mut TestAppContext) {
    let (_, cx) = settings_window(cx);
    cx.update(|_, cx| crate::plugins::install_test_settings(cx));
    settle(cx);
    let matches = search(cx, "Follow test signals");
    assert!(
        matches
            .iter()
            .any(|(page, title)| *page == 7 && title == "Follow test signals")
    );
    cx.simulate_keystrokes("enter");
    settle(cx);
    let toggle = "plugin-toggle-org.arke.test-follow";
    assert!(cx.debug_bounds(toggle).is_none());
    let mut settings = plugin_window(cx);
    settle(&mut settings);
    assert!(settings.debug_bounds("plugin-settings-window").is_some());
    assert!(settings.debug_bounds("settings-search-target").is_some());
    for selector in [
        "plugin-update-zip",
        "plugin-update",
        "plugin-rollback",
        "plugin-uninstall",
    ] {
        assert!(
            cx.debug_bounds(selector).is_some(),
            "{selector} on the Plugins page"
        );
        assert!(
            settings.debug_bounds(selector).is_none(),
            "{selector} in the options window"
        );
    }
    let bounds = settings
        .debug_bounds(toggle)
        .expect("plugin toggle visible");
    settings.simulate_click(bounds.center(), gpui::Modifiers::default());
    settle(&mut settings);
    assert_eq!(
        cx.update(|_, cx| {
            let store = crate::settings::SettingsStore::global(cx);
            store.read(cx).settings.plugins.entries["org.arke.test"].settings["follow"].clone()
        }),
        serde_json::Value::Bool(true)
    );
    let handle = settings.update(|window, _| window.window_handle());
    let button = cx
        .debug_bounds("plugin-settings")
        .expect("settings entry visible");
    cx.simulate_click(button.center(), gpui::Modifiers::default());
    let mut reopened = plugin_window(cx);
    assert_eq!(reopened.update(|window, _| window.window_handle()), handle);
}

#[cfg(feature = "plugins")]
#[gpui::test]
fn enabling_a_plugin_requires_one_permission_review(cx: &mut TestAppContext) {
    let (_, cx) = settings_window(cx);
    cx.update(|_, cx| crate::plugins::install_test_settings(cx));
    settle(cx);
    assert!(
        search(cx, "Installed plugins")
            .iter()
            .any(|(page, title)| *page == 7 && title == "Installed plugins")
    );
    cx.simulate_keystrokes("enter");
    settle(cx);
    let click = |cx: &mut VisualTestContext, selector: &'static str| {
        let bounds = cx.debug_bounds(selector).expect(selector);
        cx.simulate_click(bounds.center(), gpui::Modifiers::default());
        settle(cx);
    };
    let entry = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let store = crate::settings::SettingsStore::global(cx);
            let prefs = serde_json::to_value(&store.read(cx).settings.plugins).unwrap();
            prefs["entries"]["org.arke.test"].clone()
        })
    };
    click(cx, "plugin-enable");
    assert!(cx.debug_bounds("plugin-enable-review").is_some());
    assert!(entry(cx).is_null());
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(entry(cx).is_null());

    click(cx, "plugin-enable");
    cx.simulate_keystrokes("tab enter");
    settle(cx);
    let approved = entry(cx);
    assert_eq!(approved["enabled"], true);
    assert_eq!(approved["approval"]["package"], "test");
    assert_eq!(
        approved["approval"]["permissions"],
        serde_json::json!(["enable_index"])
    );
    assert_eq!(approved["approval"]["reviewed"], true);
    assert_eq!(approved["keep_running"], false);
    assert!(cx.debug_bounds("plugin-install-zip").is_some());
    assert!(cx.debug_bounds("plugin-folder").is_some());
    assert!(cx.debug_bounds("plugin-install").is_none());
    assert!(cx.debug_bounds("plugin-refresh").is_none());

    let resident = "plugin-keep-running-org.arke.test";
    let actions = cx.debug_bounds("plugin-actions-org.arke.test").unwrap();
    let centers = [
        resident,
        "plugin-disable",
        "plugin-settings",
        "plugin-uninstall",
    ]
    .map(|selector| cx.debug_bounds(selector).expect(selector).center());
    assert!(centers.iter().all(|center| actions.contains(center)));
    assert!(
        centers
            .windows(2)
            .all(|pair| { pair[0].x < pair[1].x && f32::from(pair[1].y - pair[0].y).abs() <= 1. })
    );
    click(cx, resident);
    assert_eq!(entry(cx)["keep_running"], true);
    click(cx, "plugin-settings");
    let mut settings = plugin_window(cx);
    settle(&mut settings);
    assert!(settings.debug_bounds(resident).is_none());
    assert!(settings.debug_bounds("plugin-keep-running").is_none());
    click(cx, "plugin-disable");
    assert_eq!(entry(cx)["enabled"], false);
}

#[cfg(feature = "plugins")]
#[gpui::test]
fn plugin_integer_and_path_settings_can_be_edited(cx: &mut TestAppContext) {
    let (_, cx) = settings_window(cx);
    cx.update(|_, cx| crate::plugins::install_test_settings(cx));
    settle(cx);
    let saved = |cx: &mut VisualTestContext, key: &str| {
        cx.update(|_, cx| {
            let store = crate::settings::SettingsStore::global(cx);
            store
                .read(cx)
                .settings
                .plugins
                .entries
                .get("org.arke.test")
                .and_then(|entry| entry.settings.get(key))
                .cloned()
        })
    };
    let click = |cx: &mut VisualTestContext, selector: &'static str| {
        let bounds = cx.debug_bounds(selector).expect(selector);
        cx.simulate_click(bounds.center(), gpui::Modifiers::default());
        settle(cx);
    };

    assert!(!search(cx, "Test result limit").is_empty());
    cx.simulate_keystrokes("enter");
    let mut settings = plugin_window(cx);
    settle(&mut settings);
    let field = settings.debug_bounds("plugin-input-limit").unwrap();
    settings.simulate_click(
        gpui::point(field.center().x, field.top() + gpui::px(10.)),
        gpui::Modifiers::default(),
    );
    settings.simulate_keystrokes("ctrl-a");
    settings.simulate_input("201");
    settings.simulate_keystrokes("enter");
    assert_eq!(saved(cx, "limit"), None);
    settings.simulate_keystrokes("ctrl-a");
    settings.simulate_input("84");
    settle(&mut settings);
    click(&mut settings, "plugin-integer-save");
    assert_eq!(saved(cx, "limit"), Some(serde_json::json!(84)));

    assert!(!search(cx, "Test excluded paths").is_empty());
    cx.simulate_keystrokes("enter");
    settle(&mut settings);
    click(&mut settings, "plugin-path-add-folder");
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|options| {
        assert!(options.directories && !options.files && options.multiple);
        Some(vec![
            r"C:\Work".into(),
            r"c:/work/".into(),
            r"D:\Media".into(),
        ])
    });
    settle(&mut settings);
    assert_eq!(
        saved(cx, "paths"),
        Some(serde_json::json!([r"C:\Work", r"D:\Media"]))
    );
    click(&mut settings, "plugin-path-add-file");
    cx.simulate_path_prompt_response(|options| {
        assert!(options.files && !options.directories);
        None
    });
    settle(&mut settings);
    click(&mut settings, "plugin-path-remove");
    assert_eq!(saved(cx, "paths").unwrap().as_array().unwrap().len(), 1);
}

#[cfg(feature = "plugins")]
#[gpui::test]
fn plugin_search_settings_opens_the_index_section(cx: &mut TestAppContext) {
    let (ws, cx) = settings_window(cx);
    settings_category(cx, &t!("settings.appearance"));
    settle(cx);
    assert!(cx.debug_bounds("global-search").is_none());
    cx.update(|window, cx| {
        ws.update(cx, |ws, cx| ws.open_plugin_search_settings(window, cx));
    });
    settle(cx);
    assert!(cx.debug_bounds("global-search").is_some());
}

/// The names of the pages, in order.
fn page_names() -> Vec<String> {
    [
        "settings.appearance",
        "settings.files",
        "settings.sorting",
        "settings.startup",
        "settings.search",
        "settings.context_menu",
        "settings.shortcuts",
        #[cfg(feature = "plugins")]
        "plugins.title",
        "settings.about",
    ]
    .iter()
    .map(|key| t!(*key).into_owned())
    .collect()
}

/// The same setting is found by its name in Traditional Chinese and by its English name, so an
/// English "search X in Settings" works in a Chinese UI.
#[gpui::test]
fn chinese_and_english_find_the_same_setting(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\s", vec![file("a.txt", 1)]);
    let (ws, cx) = setup_workspace(cx, fs, r"C:\s");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\s"));
    rust_i18n::set_locale("zh-TW");
    cx.dispatch_action(crate::workspace::OpenSettings);
    cx.run_until_parked();
    let shown = t!("settings.show_hidden").into_owned();
    assert_eq!(shown, "顯示隱藏的項目", "the UI is in Traditional Chinese");
    let want = (1, shown.clone());

    // Part of the Chinese name: the words after "show".
    let part: String = shown.chars().skip(2).collect();
    let chinese = search(cx, &part);
    assert!(chinese.contains(&want), "found in Chinese: {chinese:?}");

    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(typed(cx), "");
    cx.simulate_input("hidden ITEMS");
    settle(cx);
    let english = hits(cx);
    assert!(english.contains(&want), "found in English: {english:?}");
    assert_eq!(
        english.first(),
        chinese.first(),
        "both put the same setting first"
    );
    rust_i18n::set_locale("en");
}

/// Every page's rows are found on that page (each page notes its rows under its own index).
#[gpui::test]
fn every_page_is_searched(cx: &mut TestAppContext) {
    let (_ws, cx) = settings_window(cx);
    let cases = [
        (0, t!("settings.theme")),
        (1, t!("settings.show_hidden")),
        (1, t!("settings.fast_copy")),
        (2, t!("settings.sort_by")),
        (3, t!("settings.autostart")),
        (4, t!("settings.global_search")),
        (5, t!("openwith.title")),
        (6, t!("settings.shortcuts")),
        (page_names().len() - 1, t!("whats_new.auto")),
    ];
    cx.simulate_keystrokes("ctrl-f");
    for (page, title) in cases {
        cx.simulate_keystrokes("ctrl-a");
        cx.simulate_input(&title);
        settle(cx);
        let found = hits(cx);
        assert!(
            found.contains(&(page, title.to_string())),
            "{title} on page {page}: {found:?}"
        );
    }
}

/// Enter goes to the hit: its page shows, the box empties, and the row is lit and scrolled into
/// view.
#[gpui::test]
fn enter_shows_the_page_and_lights_the_setting(cx: &mut TestAppContext) {
    let (ws, cx) = settings_window(cx);
    assert_eq!(target(&ws, cx), (0, None), "Appearance first");
    let title = t!("settings.fast_recycle").into_owned();
    let found = search(cx, &title.to_lowercase());
    assert_eq!(found.first(), Some(&(1, title.clone())), "{found:?}");
    assert!(cx.debug_bounds("settings-search-results").is_some());
    assert!(cx.debug_bounds("settings-search-target").is_none());

    cx.simulate_keystrokes("enter");
    settle(cx);
    assert_eq!(target(&ws, cx), (1, Some(title)), "Files, with the row lit");
    assert_eq!(typed(cx), "", "the box empties");
    assert!(cx.debug_bounds("settings-search-results").is_none());
    let lit = cx
        .debug_bounds("settings-search-target")
        .expect("the row is lit");
    let viewport = cx.update(|window, _| window.viewport_size());
    assert!(
        lit.top() >= gpui::px(0.) && lit.bottom() <= viewport.height,
        "the row is scrolled into view: {lit:?} in {viewport:?}"
    );
    let (scrolled, _) = read_settings(&ws, cx, |p, _| p.scroll_for_test()).unwrap();
    assert!(scrolled < gpui::px(0.), "the page scrolled down to it");

    // Another page from the categories: nothing is lit there.
    settings_category(cx, &t!("settings.sorting"));
    settle(cx);
    assert!(cx.debug_bounds("settings-search-target").is_none());
}

/// Up and Down move through the hits; Enter goes to the one picked. Clicking a hit goes there too.
#[gpui::test]
fn arrows_pick_a_hit_and_a_click_goes_there(cx: &mut TestAppContext) {
    let (ws, cx) = settings_window(cx);
    let found = search(cx, "sort");
    assert!(found.len() >= 2, "{found:?}");
    cx.simulate_keystrokes("down down up");
    cx.run_until_parked();
    assert!(in_box(cx), "the arrows leave the cursor in the box");
    cx.simulate_keystrokes("enter");
    settle(cx);
    let (page, title) = found[1].clone();
    let lit = (!page_names().contains(&title)).then_some(title);
    assert_eq!(target(&ws, cx), (page, lit));

    let found = search(cx, &t!("settings.autostart").to_lowercase());
    assert_eq!(found.first().map(|h| h.0), Some(3), "{found:?}");
    let bounds = cx
        .debug_bounds("settings-search-hit 0")
        .expect("the first hit is drawn");
    cx.simulate_click(bounds.center(), gpui::Modifiers::none());
    settle(cx);
    assert_eq!(
        target(&ws, cx),
        (3, Some(t!("settings.autostart").into_owned()))
    );
}

/// Esc empties the box and the page shows again; Esc in the empty box gives the focus back to the
/// page, and the next Esc closes Settings as before.
#[gpui::test]
fn escape_clears_then_leaves(cx: &mut TestAppContext) {
    let (_ws, cx) = settings_window(cx);
    let found = search(cx, "theme");
    assert!(!found.is_empty());
    assert!(cx.debug_bounds("settings-search-results").is_some());

    cx.simulate_keystrokes("escape");
    settle(cx);
    assert_eq!(typed(cx), "");
    assert!(cx.debug_bounds("settings-search-results").is_none());
    assert!(in_box(cx), "the cursor stays in the box");
    assert!(shown_page(cx).is_some());

    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!in_box(cx));
    assert!(shown_page(cx).is_some(), "Settings stays open");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(shown_page(cx), None);
}

/// Picking a category while searching shows that page (the box empties); nothing matching shows
/// a line saying so.
#[gpui::test]
fn a_category_ends_the_search(cx: &mut TestAppContext) {
    let (ws, cx) = settings_window(cx);
    assert!(search(cx, "zzzz no such setting").is_empty());
    assert!(cx.debug_bounds("settings-search-results").is_some());
    settings_category(cx, &t!("settings.files"));
    settle(cx);
    assert_eq!(typed(cx), "");
    assert!(cx.debug_bounds("settings-search-results").is_none());
    assert_eq!(target(&ws, cx), (1, None), "the Files page is shown");
}

/// What a drag with no key does is found by its name, on the Files page.
#[gpui::test]
fn the_drag_default_setting_is_found(cx: &mut TestAppContext) {
    let (ws, cx) = settings_window(cx);
    let title = t!("settings.drag_default").into_owned();
    let found = search(cx, &title.to_lowercase());
    assert_eq!(found.first(), Some(&(1, title.clone())), "{found:?}");
    cx.simulate_keystrokes("enter");
    settle(cx);
    assert_eq!(target(&ws, cx), (1, Some(title)), "Files, with the row lit");
}
