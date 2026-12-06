use orion::core::expose::{
    expose_close_dispatcher, expose_focus_dispatcher, expose_unhide_dispatcher, grid_columns,
    grid_next_index, is_valid_window_address, normalize_shm_pixels, parse_expose_context,
    parse_window_handle, ExposeContext,
};
use orion::core::i18n::{expose_label, ExposeKey, Language};
use serde_json::{json, Value};

fn client(
    address: &str,
    title: &str,
    class: &str,
    workspace_id: i32,
    workspace_name: &str,
    focus_history_id: i32,
) -> Value {
    json!({
        "address": address,
        "title": title,
        "class": class,
        "mapped": true,
        "size": [1280, 720],
        "workspace": { "id": workspace_id, "name": workspace_name },
        "focusHistoryID": focus_history_id
    })
}

#[test]
fn parses_filters_sorts_and_marks_focus() {
    let mut unmapped = client("0x3", "Unmapped", "app", 7, "7", 0);
    unmapped["mapped"] = json!(false);
    let clients = json!([
        client("0x2", "Older", "editor", 7, "7", 2),
        client("0x1", "Focused", "terminal", 7, "7", 0),
        client("0xa", "Hidden", "browser", -99, "special:hidden", 0),
        unmapped,
        client("0x4", "Shell", "com.orion.Shell", 7, "7", 0),
        client("0x5", "", "", 7, "7", 0),
        client("not-an-address", "Bad", "app", 7, "7", 0),
        client("0x6", "Elsewhere", "app", 8, "8", 0),
    ]);
    let context = parse_expose_context(&clients.to_string(), r#"{"id":7,"name":"7"}"#);

    assert_eq!(context.active_workspace_id, 7);
    assert_eq!(context.windows.len(), 2);
    assert_eq!(context.windows[0].address, "0x1");
    assert!(context.windows[0].focused);
    assert_eq!(context.windows[0].width, 1280);
    assert_eq!(context.windows[0].height, 720);
    assert_eq!(context.windows[1].address, "0x2");
    assert!(!context.windows[1].focused);
    assert_eq!(context.hidden.len(), 1);
    assert_eq!(context.hidden[0].address, "0xa");
    assert!(context.hidden[0].hidden);
    assert!(!context.hidden[0].focused);
}

#[test]
fn corrupt_context_json_is_graceful() {
    assert_eq!(
        parse_expose_context("not json", "{}"),
        ExposeContext::default()
    );
    let context = parse_expose_context("[]", "not json");
    assert_eq!(context, ExposeContext::default());
}

#[test]
fn window_addresses_and_handles_are_validated() {
    assert!(is_valid_window_address("0x123abcDEF"));
    assert_eq!(parse_window_handle("0x1234"), Some(0x1234));
    assert_eq!(parse_window_handle("0x123456789abcdef0"), Some(0x9abcdef0));
    for invalid in ["", "0x", "0X1", "1234", "0xgg", "0x123456789abcdef00"] {
        assert!(!is_valid_window_address(invalid));
        assert_eq!(parse_window_handle(invalid), None);
    }
}

#[test]
fn normalizes_abgr_alpha_and_inverted_rows() {
    let raw = [
        [1, 2, 3, 4],
        [5, 6, 7, 8],
        [9, 10, 11, 12],
        [13, 14, 15, 16],
    ]
    .concat();
    let thumbnail = normalize_shm_pixels("0x1".into(), &raw, 2, 2, 8, true, true, true, 0);
    let thumbnail = thumbnail.expect("valid pixels must normalize");
    assert_eq!(thumbnail.width, 2);
    assert_eq!(thumbnail.height, 2);
    assert_eq!(thumbnail.stride, 8);
    assert_eq!(
        thumbnail.pixels,
        [11, 10, 9, 255, 15, 14, 13, 255, 3, 2, 1, 255, 7, 6, 5, 255]
    );
}

#[test]
fn downscales_with_aspect_ratio_and_tight_stride() {
    let mut raw = vec![0; 40];
    for y in 0..2 {
        for x in 0..4 {
            let offset = y * 20 + x * 4;
            let value = (y * 4 + x) as u8;
            raw[offset..offset + 4].copy_from_slice(&[value, value + 1, value + 2, value + 3]);
        }
    }
    let thumbnail = normalize_shm_pixels("0x1".into(), &raw, 4, 2, 20, false, false, false, 2)
        .expect("valid pixels must downscale");
    assert_eq!(
        (thumbnail.width, thumbnail.height, thumbnail.stride),
        (2, 1, 8)
    );
    assert_eq!(thumbnail.pixels, [0, 1, 2, 3, 2, 3, 4, 5]);
    let tall = normalize_shm_pixels("0x1".into(), &raw, 4, 2, 20, false, false, false, 1);
    assert_eq!(tall.expect("valid thumbnail").height, 1);
}

#[test]
fn rejects_invalid_pixel_buffers() {
    let raw = [0; 16];
    assert!(normalize_shm_pixels("0x1".into(), &raw, 0, 2, 8, false, false, false, 0).is_none());
    assert!(normalize_shm_pixels("0x1".into(), &raw, 2, 2, 7, false, false, false, 0).is_none());
    assert!(
        normalize_shm_pixels("0x1".into(), &raw[..15], 2, 2, 8, false, false, false, 0).is_none()
    );
}

#[test]
fn grid_navigation_clamps_at_edges_and_empty_grids() {
    assert_eq!(
        (0..=10).map(grid_columns).collect::<Vec<_>>(),
        [1, 1, 2, 2, 2, 3, 3, 3, 3, 3, 4]
    );
    assert_eq!(grid_next_index(0, 0, 3, 1, 1), 0);
    assert_eq!(grid_next_index(0, 5, 3, -1, -1), 0);
    assert_eq!(grid_next_index(2, 5, 3, 1, 0), 2);
    assert_eq!(grid_next_index(2, 5, 3, 0, 1), 4);
    assert_eq!(grid_next_index(4, 5, 3, 1, 1), 4);
    assert_eq!(grid_next_index(99, 5, 0, 0, 0), 4);
}

#[test]
fn dispatchers_are_exact_and_reject_injection() {
    assert_eq!(
        expose_focus_dispatcher("0x1a").as_deref(),
        Some("hl.dsp.focus({ window = \"address:0x1a\" })")
    );
    assert_eq!(
        expose_unhide_dispatcher("0x1a", 4).as_deref(),
        Some("hl.dsp.window.move({ workspace = 4, window = \"address:0x1a\", follow = false })")
    );
    assert_eq!(
        expose_close_dispatcher("0x1a").as_deref(),
        Some("hl.dsp.window.close({ window = \"address:0x1a\" })")
    );
    let injection = "0x1\" })";
    assert_eq!(expose_focus_dispatcher(injection), None);
    assert_eq!(expose_unhide_dispatcher(injection, 4), None);
    assert_eq!(expose_close_dispatcher(injection), None);
}

#[test]
fn expose_labels_are_bilingual() {
    let labels = [
        (ExposeKey::TabWindows, "Windows", "Ventanas"),
        (ExposeKey::TabHidden, "Hidden", "Ocultas"),
        (
            ExposeKey::EmptyWindows,
            "No open windows on this desktop",
            "No hay ventanas abiertas en este escritorio",
        ),
        (
            ExposeKey::EmptyHidden,
            "No hidden windows",
            "No hay ventanas ocultas",
        ),
        (ExposeKey::CloseWindow, "Close window", "Cerrar ventana"),
    ];
    for (key, english, spanish) in labels {
        assert_eq!(expose_label(Language::En, key), english);
        assert_eq!(expose_label(Language::Es, key), spanish);
    }
}
