use crate::core::expose::{normalize_shm_pixels, parse_window_handle, ExposeThumbnail};
use protocol::{BufferInfo, CaptureState};
use std::{
    env,
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom},
    os::fd::AsFd,
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};
use wayland_client::{Connection, EventQueue};

mod protocol;

const WINDOW_TIMEOUT: Duration = Duration::from_millis(400);
const MAX_CAPTURE_WIDTH: u32 = 1440;
const MAX_BUFFER_BYTES: u64 = 256 * 1024 * 1024;
static FILE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub fn capture_window_thumbnails(addresses: &[String], on_ready: &mut dyn FnMut(ExposeThumbnail)) {
    let Ok(connection) = Connection::connect_to_env() else {
        return;
    };
    let mut queue = connection.new_event_queue();
    let qh = queue.handle();
    let mut state = CaptureState::default();
    let _registry = connection.display().get_registry(&qh, ());
    if queue.roundtrip(&mut state).is_err() {
        return;
    }
    let (Some(shm), Some(manager)) = (state.shm.clone(), state.manager.clone()) else {
        return;
    };

    for address in addresses {
        let Some(handle) = parse_window_handle(address) else {
            continue;
        };
        state.reset_window();
        let frame = manager.capture_toplevel(0, handle, &qh, ());
        let ready = pump_until(&connection, &mut queue, &mut state, |s| {
            s.buffer_done || s.finished
        });
        if !ready || state.finished {
            tracing::debug!(%address, ready, "Expose capture produced no buffer");
            frame.destroy();
            continue;
        }
        let Some(info) = state.buffer else {
            frame.destroy();
            continue;
        };
        let Some(size) = buffer_size(info) else {
            frame.destroy();
            continue;
        };
        let Some(mut file) = temporary_file(size) else {
            frame.destroy();
            continue;
        };
        let pool = shm.create_pool(file.as_fd(), size as i32, &qh, ());
        let buffer = pool.create_buffer(
            0,
            info.width,
            info.height,
            info.stride,
            info.format,
            &qh,
            (),
        );
        frame.copy(&buffer, 1);
        let completed = pump_until(&connection, &mut queue, &mut state, |s| s.finished);
        if completed && state.ready {
            let mut raw = Vec::new();
            if file.seek(SeekFrom::Start(0)).is_ok() && file.read_to_end(&mut raw).is_ok() {
                if let Some(thumbnail) = normalize_shm_pixels(
                    address.clone(),
                    &raw,
                    info.width as u32,
                    info.height as u32,
                    info.stride as u32,
                    info.is_abgr,
                    info.opaque,
                    state.y_invert,
                    MAX_CAPTURE_WIDTH,
                ) {
                    on_ready(thumbnail);
                }
            }
        } else {
            tracing::debug!(%address, completed, "Expose capture did not complete");
        }
        buffer.destroy();
        pool.destroy();
        frame.destroy();
    }
}

fn pump_until(
    _connection: &Connection,
    queue: &mut EventQueue<CaptureState>,
    state: &mut CaptureState,
    done: impl Fn(&CaptureState) -> bool,
) -> bool {
    let start = Instant::now();
    while !done(state) && start.elapsed() < WINDOW_TIMEOUT {
        let _ = queue.roundtrip(state);
        thread::sleep(Duration::from_millis(5));
    }
    done(state)
}

fn buffer_size(info: BufferInfo) -> Option<u64> {
    if info.width <= 0 || info.height <= 0 || info.stride <= 0 {
        return None;
    }
    let size = u64::try_from(info.stride)
        .ok()?
        .checked_mul(u64::try_from(info.height).ok()?)?;
    (size <= MAX_BUFFER_BYTES && size <= i32::MAX as u64).then_some(size)
}

fn temporary_file(size: u64) -> Option<File> {
    let directory = env::var_os("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
        .filter(|path| path.is_dir())
        .unwrap_or_else(env::temp_dir);
    for _ in 0..16 {
        let sequence = FILE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = directory.join(format!(".orion-expose-{}-{sequence}", std::process::id()));
        match OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => {
                if file.set_len(size).is_err() {
                    let _ = std::fs::remove_file(path);
                    return None;
                }
                let _ = std::fs::remove_file(path);
                return Some(file);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return None,
        }
    }
    None
}
