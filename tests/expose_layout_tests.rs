use orion::core::expose::ExposeWindow;
use orion::core::expose_layout::{
    compute_gnome_layout, parse_monitor_logical_size, slot_next_index, ExposeSlot,
};

fn window(index: usize, width: i32, height: i32) -> ExposeWindow {
    ExposeWindow {
        address: format!("0x{index:x}"),
        title: format!("window {index}"),
        class: "test".to_string(),
        workspace_id: 1,
        hidden: false,
        width,
        height,
        focus_history_id: index as i32,
        focused: index == 0,
    }
}

fn assert_valid(slots: &[ExposeSlot], windows: &[ExposeWindow], mon: (i32, i32)) {
    assert_eq!(slots.len(), windows.len());
    for (slot, win) in slots.iter().zip(windows) {
        assert_eq!(slot.address, win.address);
        assert!(slot.x >= 0 && slot.y >= 0, "slot starts inside monitor");
        assert!(slot.x + slot.width <= mon.0, "slot ends inside width");
        assert!(slot.y + slot.height <= mon.1, "slot ends inside height");
        let real = f64::from(win.width) / f64::from(win.height);
        let fitted = f64::from(slot.width) / f64::from(slot.height);
        assert!((real - fitted).abs() / real < 0.03, "aspect ratio kept");
        assert!(slot.width < win.width, "windows are scaled down");
    }
    for (i, a) in slots.iter().enumerate() {
        for b in &slots[i + 1..] {
            let apart = a.x + a.width <= b.x
                || b.x + b.width <= a.x
                || a.y + a.height <= b.y
                || b.y + b.height <= a.y;
            assert!(apart, "slots {} and {} overlap", a.address, b.address);
        }
    }
}

#[test]
fn monitor_size_uses_focused_monitor_and_scale() {
    let json = r#"[
        {"width":1920,"height":1080,"scale":1.0,"transform":0,"focused":false},
        {"width":3840,"height":2160,"scale":2.0,"transform":0,"focused":true}
    ]"#;
    assert_eq!(parse_monitor_logical_size(json), (1920, 1080));
    let fractional = r#"[{"width":2880,"height":1800,"scale":1.5,"focused":true}]"#;
    assert_eq!(parse_monitor_logical_size(fractional), (1920, 1200));
}

#[test]
fn monitor_size_swaps_rotated_transforms() {
    for transform in [1, 3, 5, 7] {
        let json = format!(
            r#"[{{"width":1920,"height":1080,"scale":1.0,"transform":{transform},"focused":true}}]"#
        );
        assert_eq!(parse_monitor_logical_size(&json), (1080, 1920));
    }
    let flipped = r#"[{"width":1920,"height":1080,"scale":1.0,"transform":2,"focused":true}]"#;
    assert_eq!(parse_monitor_logical_size(flipped), (1920, 1080));
}

#[test]
fn monitor_size_falls_back_to_first_then_default() {
    let first = r#"[{"width":2560,"height":1440,"scale":1.0,"focused":false}]"#;
    assert_eq!(parse_monitor_logical_size(first), (2560, 1440));
    for bad in ["", "not json", "[]", "{}", r#"[{"width":0,"height":0}]"#] {
        assert_eq!(parse_monitor_logical_size(bad), (1920, 1080), "{bad}");
    }
    let zero_scale = r#"[{"width":1280,"height":720,"scale":0.0,"focused":true}]"#;
    assert_eq!(parse_monitor_logical_size(zero_scale), (1280, 720));
}

#[test]
fn empty_layout_has_no_slots() {
    assert!(compute_gnome_layout(&[], 1920, 1080).is_empty());
}

#[test]
fn single_window_is_centered_and_capped() {
    let windows = [window(0, 1600, 900)];
    let slots = compute_gnome_layout(&windows, 1920, 1080);
    assert_valid(&slots, &windows, (1920, 1080));
    let slot = &slots[0];
    assert!(slot.width <= (1600.0 * 0.85) as i32 + 1);
    let left = slot.x;
    let right = 1920 - (slot.x + slot.width);
    assert!((left - right).abs() <= 1, "horizontally centered");
    let top = slot.y - 74;
    let bottom = (1080 - 44) - (slot.y + slot.height);
    assert!((top - bottom).abs() <= 1, "vertically centered");
}

#[test]
fn invalid_window_size_uses_fallback_dimensions() {
    let windows = [window(0, 0, 0)];
    let slots = compute_gnome_layout(&windows, 1920, 1080);
    assert_eq!(slots.len(), 1);
    let ratio = f64::from(slots[0].width) / f64::from(slots[0].height);
    assert!((ratio - 960.0 / 640.0).abs() < 0.02);
}

#[test]
fn two_windows_share_one_row() {
    let windows = [window(0, 1280, 720), window(1, 1280, 720)];
    let slots = compute_gnome_layout(&windows, 1920, 1080);
    assert_valid(&slots, &windows, (1920, 1080));
    assert_eq!(slots[0].y, slots[1].y);
}

#[test]
fn three_uneven_windows_fit_without_overlap() {
    let windows = [
        window(0, 1400, 900),
        window(1, 600, 1000),
        window(2, 1800, 500),
    ];
    let slots = compute_gnome_layout(&windows, 1920, 1080);
    assert_valid(&slots, &windows, (1920, 1080));
}

#[test]
fn three_equal_windows_make_two_centered_rows() {
    let windows = [
        window(0, 1000, 700),
        window(1, 1000, 700),
        window(2, 1000, 700),
    ];
    let slots = compute_gnome_layout(&windows, 1920, 1080);
    assert_valid(&slots, &windows, (1920, 1080));
    assert_eq!(slots[0].y, slots[1].y);
    assert!(slots[2].y > slots[0].y + slots[0].height);
    let lower_center = slots[2].x + slots[2].width / 2;
    assert!((lower_center - 960).abs() <= 1, "bottom row centered");
}

#[test]
fn six_windows_fit_inside_monitor() {
    let windows: Vec<_> = (0..6)
        .map(|i| window(i, 900 + (i as i32) * 150, 600 + (i as i32 % 3) * 120))
        .collect();
    for mon in [(1920, 1080), (1280, 720), (1080, 1920)] {
        let slots = compute_gnome_layout(&windows, mon.0, mon.1);
        assert_valid(&slots, &windows, mon);
    }
}

fn slot(x: i32, y: i32) -> ExposeSlot {
    ExposeSlot {
        address: String::new(),
        x,
        y,
        width: 400,
        height: 300,
    }
}

#[test]
fn navigation_follows_uneven_rows() {
    // Two on top, one centered below.
    let slots = [slot(300, 100), slot(760, 100), slot(530, 500)];
    assert_eq!(slot_next_index(&slots, 0, 1, 0), 1);
    assert_eq!(slot_next_index(&slots, 1, -1, 0), 0);
    assert_eq!(slot_next_index(&slots, 0, 0, 1), 2);
    assert_eq!(slot_next_index(&slots, 1, 0, 1), 2);
    assert_eq!(
        slot_next_index(&slots, 2, 0, -1),
        0,
        "ties go to the nearest column"
    );
    assert_eq!(slot_next_index(&slots, 2, 1, 0), 2, "no neighbor stays put");
    assert_eq!(slot_next_index(&slots, 0, -1, 0), 0);
    assert_eq!(slot_next_index(&slots, 0, 0, -1), 0);
}

#[test]
fn navigation_handles_degenerate_input() {
    assert_eq!(slot_next_index(&[], 3, 1, 0), 0);
    let slots = [slot(0, 0), slot(500, 0)];
    assert_eq!(slot_next_index(&slots, 9, -1, 0), 0);
    assert_eq!(slot_next_index(&slots, 0, 0, 0), 0);
}
