use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExposeTab {
    Windows,
    Hidden,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExposeWindow {
    pub address: String,
    pub title: String,
    pub class: String,
    pub workspace_id: i32,
    pub hidden: bool,
    pub width: i32,
    pub height: i32,
    pub focus_history_id: i32,
    pub focused: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExposeThumbnail {
    pub address: String,
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub pixels: Vec<u8>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExposeContext {
    pub windows: Vec<ExposeWindow>,
    pub hidden: Vec<ExposeWindow>,
    pub active_workspace_id: i32,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Client {
    address: String,
    title: String,
    class: String,
    mapped: bool,
    size: [i32; 2],
    workspace: Workspace,
    #[serde(rename = "focusHistoryID")]
    focus_history_id: i32,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Workspace {
    id: i32,
    name: String,
}

pub fn is_valid_window_address(address: &str) -> bool {
    address.strip_prefix("0x").is_some_and(|hex| {
        (1..=16).contains(&hex.len()) && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
    })
}

pub fn parse_window_handle(address: &str) -> Option<u32> {
    let hex = address.strip_prefix("0x")?;
    let value = u64::from_str_radix(hex, 16).ok()?;
    is_valid_window_address(address).then_some(value as u32)
}

pub fn parse_expose_context(clients_json: &str, active_workspace_json: &str) -> ExposeContext {
    let active_workspace_id = serde_json::from_str::<Workspace>(active_workspace_json)
        .map_or(0, |workspace| workspace.id);
    let clients = serde_json::from_str::<Vec<Client>>(clients_json).unwrap_or_default();
    let mut context = ExposeContext {
        active_workspace_id,
        ..ExposeContext::default()
    };
    for client in clients {
        if !client.mapped
            || client.class == "com.orion.Shell"
            || (client.title.is_empty() && client.class.is_empty())
            || !is_valid_window_address(&client.address)
        {
            continue;
        }
        let hidden = client.workspace.name == "special:hidden";
        if !hidden && client.workspace.id != active_workspace_id {
            continue;
        }
        let window = ExposeWindow {
            address: client.address,
            title: client.title,
            class: client.class,
            workspace_id: client.workspace.id,
            hidden,
            width: client.size[0],
            height: client.size[1],
            focus_history_id: client.focus_history_id,
            focused: client.focus_history_id == 0 && !hidden,
        };
        if hidden {
            context.hidden.push(window);
        } else {
            context.windows.push(window);
        }
    }
    context
        .windows
        .sort_by_key(|window| window.focus_history_id);
    context.hidden.sort_by_key(|window| window.focus_history_id);
    context
}

#[allow(clippy::too_many_arguments)]
pub fn normalize_shm_pixels(
    address: String,
    raw: &[u8],
    width: u32,
    height: u32,
    stride: u32,
    is_abgr: bool,
    opaque: bool,
    y_invert: bool,
    max_width: u32,
) -> Option<ExposeThumbnail> {
    if width == 0 || height == 0 || stride < width.checked_mul(4)? {
        return None;
    }
    let required = (stride as usize).checked_mul(height as usize)?;
    if raw.len() < required {
        return None;
    }
    let out_w = if max_width > 0 {
        width.min(max_width)
    } else {
        width
    };
    let out_h = ((height as u64 * out_w as u64) / width as u64).max(1) as u32;
    let out_stride = out_w.checked_mul(4)?;
    let mut pixels = vec![0; (out_stride as usize).checked_mul(out_h as usize)?];
    for y in 0..out_h {
        let source_y = (y as u64 * height as u64 / out_h as u64) as u32;
        let source_y = if y_invert {
            height - 1 - source_y
        } else {
            source_y
        };
        for x in 0..out_w {
            let source_x = (x as u64 * width as u64 / out_w as u64) as u32;
            let source = source_y as usize * stride as usize + source_x as usize * 4;
            let target = y as usize * out_stride as usize + x as usize * 4;
            let (blue, red) = if is_abgr { (2, 0) } else { (0, 2) };
            pixels[target] = raw[source + blue];
            pixels[target + 1] = raw[source + 1];
            pixels[target + 2] = raw[source + red];
            pixels[target + 3] = if opaque { 255 } else { raw[source + 3] };
        }
    }
    Some(ExposeThumbnail {
        address,
        width: out_w,
        height: out_h,
        stride: out_stride,
        pixels,
    })
}

pub fn grid_columns(count: usize) -> usize {
    match count {
        0..=1 => 1,
        2..=4 => 2,
        5..=9 => 3,
        _ => 4,
    }
}

pub fn grid_next_index(current: usize, count: usize, cols: usize, dx: i32, dy: i32) -> usize {
    if count == 0 {
        return 0;
    }
    let cols = cols.max(1);
    let current = current.min(count - 1);
    let rows = count.div_ceil(cols);
    let row = (current / cols) as i64;
    let col = (current % cols) as i64;
    let row = (row + i64::from(dy)).clamp(0, rows as i64 - 1) as usize;
    let col = (col + i64::from(dx)).clamp(0, cols as i64 - 1) as usize;
    (row * cols + col).min(count - 1)
}

fn address_argument(address: &str) -> Option<String> {
    is_valid_window_address(address).then(|| format!("address:{address}"))
}

pub fn expose_focus_dispatcher(address: &str) -> Option<String> {
    let address = address_argument(address)?;
    Some(format!("hl.dsp.focus({{ window = \"{address}\" }})"))
}

pub fn expose_unhide_dispatcher(address: &str, workspace_id: i32) -> Option<String> {
    let address = address_argument(address)?;
    Some(format!(
        "hl.dsp.window.move({{ workspace = {workspace_id}, window = \"{address}\", follow = false }})"
    ))
}

pub fn expose_close_dispatcher(address: &str) -> Option<String> {
    let address = address_argument(address)?;
    Some(format!("hl.dsp.window.close({{ window = \"{address}\" }})"))
}
