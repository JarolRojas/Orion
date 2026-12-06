use wayland_client::{
    protocol::{wl_buffer, wl_registry, wl_shm, wl_shm_pool},
    Connection, Dispatch, QueueHandle, WEnum,
};
use wayland_protocols_hyprland::toplevel_export::v1::client::{
    hyprland_toplevel_export_frame_v1 as frame_protocol,
    hyprland_toplevel_export_manager_v1 as manager_protocol,
};

#[derive(Clone, Copy)]
pub(super) struct BufferInfo {
    pub(super) format: wl_shm::Format,
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) stride: i32,
    pub(super) is_abgr: bool,
    pub(super) opaque: bool,
}

#[derive(Default)]
pub(super) struct CaptureState {
    pub(super) shm: Option<wl_shm::WlShm>,
    pub(super) manager: Option<manager_protocol::HyprlandToplevelExportManagerV1>,
    pub(super) buffer: Option<BufferInfo>,
    pub(super) buffer_done: bool,
    pub(super) finished: bool,
    pub(super) ready: bool,
    pub(super) y_invert: bool,
}

impl CaptureState {
    pub(super) fn reset_window(&mut self) {
        self.buffer = None;
        self.buffer_done = false;
        self.finished = false;
        self.ready = false;
        self.y_invert = false;
    }
}

impl Dispatch<wl_registry::WlRegistry, ()> for CaptureState {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            match interface.as_str() {
                "wl_shm" => state.shm = Some(registry.bind(name, version.min(1), qh, ())),
                "hyprland_toplevel_export_manager_v1" => {
                    state.manager = Some(registry.bind(name, version.min(2), qh, ()))
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<wl_shm::WlShm, ()> for CaptureState {
    fn event(
        _: &mut Self,
        _: &wl_shm::WlShm,
        _: wl_shm::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_shm_pool::WlShmPool, ()> for CaptureState {
    fn event(
        _: &mut Self,
        _: &wl_shm_pool::WlShmPool,
        _: wl_shm_pool::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_buffer::WlBuffer, ()> for CaptureState {
    fn event(
        _: &mut Self,
        _: &wl_buffer::WlBuffer,
        _: wl_buffer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<manager_protocol::HyprlandToplevelExportManagerV1, ()> for CaptureState {
    fn event(
        _: &mut Self,
        _: &manager_protocol::HyprlandToplevelExportManagerV1,
        _: manager_protocol::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<frame_protocol::HyprlandToplevelExportFrameV1, ()> for CaptureState {
    fn event(
        state: &mut Self,
        _: &frame_protocol::HyprlandToplevelExportFrameV1,
        event: frame_protocol::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            frame_protocol::Event::Buffer {
                format: WEnum::Value(format),
                width,
                height,
                stride,
            } => {
                let (is_abgr, opaque) = match format {
                    wl_shm::Format::Argb8888 => (false, false),
                    wl_shm::Format::Xrgb8888 => (false, true),
                    wl_shm::Format::Abgr8888 => (true, false),
                    wl_shm::Format::Xbgr8888 => (true, true),
                    _ => return,
                };
                state.buffer = Some(BufferInfo {
                    format,
                    width: width as i32,
                    height: height as i32,
                    stride: stride as i32,
                    is_abgr,
                    opaque,
                });
            }
            frame_protocol::Event::BufferDone => state.buffer_done = true,
            frame_protocol::Event::Flags {
                flags: WEnum::Value(flags),
            } => {
                state.y_invert = flags.contains(frame_protocol::Flags::YInvert);
            }
            frame_protocol::Event::Ready { .. } => {
                state.ready = true;
                state.finished = true;
            }
            frame_protocol::Event::Failed => state.finished = true,
            _ => {}
        }
    }
}
