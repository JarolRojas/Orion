use orion::core::events::ShellEvent;
use orion::core::ipc::{decode_command, encode_command, IpcCommand, IpcResponse};
use orion::services::expose::query_expose_context_from_socket;
use orion::services::ipc::{run_server, send_command};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::UnixListener,
};

static TEST_SEQUENCE: AtomicU64 = AtomicU64::new(0);

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        let sequence = TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "orion-expose-service-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("create isolated test directory");
        Self(path)
    }

    fn socket_path(&self) -> PathBuf {
        self.0.join("hyprland.sock")
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[tokio::test]
async fn socket_query_splits_hidden_and_sorts_focus_history() {
    let directory = TestDir::new();
    let socket_path = directory.socket_path();
    let listener = UnixListener::bind(&socket_path).expect("bind test Hyprland socket");
    let server = tokio::spawn(async move {
        serve_request(&listener, b"j/clients", clients_json()).await;
        serve_request(&listener, b"j/activeworkspace", workspace_json()).await;
    });

    let context = query_expose_context_from_socket(&socket_path).await;

    assert_eq!(context.active_workspace_id, 7);
    assert_eq!(context.windows.len(), 2);
    assert_eq!(context.windows[0].address, "0x2");
    assert_eq!(context.windows[1].address, "0x1");
    assert_eq!(context.hidden.len(), 1);
    assert_eq!(context.hidden[0].address, "0x3");
    server.await.expect("join test socket server");
}

#[tokio::test]
async fn missing_socket_returns_empty_context() {
    let directory = TestDir::new();
    let context = query_expose_context_from_socket(&directory.socket_path()).await;

    assert!(context.windows.is_empty());
    assert!(context.hidden.is_empty());
}

#[test]
fn expose_command_roundtrips_through_json() {
    let encoded = encode_command(&IpcCommand::Expose).expect("encode expose command");
    assert_eq!(encoded, r#"{"command":"expose"}"#);
    assert_eq!(
        decode_command(&encoded).expect("decode expose command"),
        IpcCommand::Expose
    );
}

#[tokio::test]
async fn ipc_expose_command_emits_toggle_expose_event() {
    let directory = TestDir::new();
    let socket_path = directory.socket_path();
    let (events_tx, events_rx) = async_channel::bounded(1);
    let server = tokio::spawn(run_server(socket_path.clone(), events_tx));
    wait_for_socket(&socket_path).await;

    let response = send_command(&socket_path, &IpcCommand::Expose)
        .await
        .expect("send expose command");
    assert_eq!(response, IpcResponse::Ok { message: None });
    let event = events_rx.try_recv().expect("toggle expose event emitted");
    assert!(matches!(event, ShellEvent::ToggleExpose(_)));
    server.abort();
}

async fn wait_for_socket(path: &Path) {
    for _ in 0..200 {
        if path.exists() {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("IPC socket was not created in time");
}

async fn serve_request(listener: &UnixListener, expected: &[u8], response: &str) {
    let (mut stream, _) = listener.accept().await.expect("accept socket query");
    let mut request = Vec::new();
    let mut chunk = [0_u8; 128];
    loop {
        let count = stream.read(&mut chunk).await.expect("read socket query");
        if count == 0 {
            break;
        }
        request.extend_from_slice(&chunk[..count]);
        while request.last() == Some(&0) {
            request.pop();
        }
        if request == expected {
            break;
        }
        assert!(request.len() < 4096, "unexpectedly large socket query");
    }
    assert_eq!(request, expected);
    stream
        .write_all(response.as_bytes())
        .await
        .expect("write socket response");
    stream.shutdown().await.expect("finish socket response");
}

fn clients_json() -> &'static str {
    r#"[
        {"address":"0x1","class":"Firefox","title":"Older","mapped":true,"workspace":{"id":7,"name":"7"},"focusHistoryID":8},
        {"address":"0x2","class":"Code","title":"Recent","mapped":true,"workspace":{"id":7,"name":"7"},"focusHistoryID":2},
        {"address":"0x3","class":"Firefox","title":"Hidden","mapped":true,"workspace":{"id":-99,"name":"special:hidden"},"focusHistoryID":0}
    ]"#
}

fn workspace_json() -> &'static str {
    r#"{"id":7,"name":"7"}"#
}
