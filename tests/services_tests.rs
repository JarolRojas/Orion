use async_channel::Receiver;
use orion::core::events::{ShellEvent, ToastMessage};
use orion::core::i18n::Language;
use orion::core::ipc::{decode_response, IpcCommand, IpcResponse};
use orion::services::hyprland::{wait_for_window_change, watch_workspaces};
use orion::services::ipc::{run_server, send_command};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::task::JoinHandle;
use tokio::time::{sleep, timeout};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TestDir(PathBuf);

impl TestDir {
    fn new(label: &str) -> Self {
        let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "orion-services-{label}-{}-{id}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

async fn start_server(path: PathBuf) -> (JoinHandle<Result<(), String>>, Receiver<ShellEvent>) {
    let (sender, receiver) = async_channel::unbounded();
    let server = tokio::spawn(run_server(path.clone(), sender));
    for _ in 0..100 {
        if path.exists() {
            break;
        }
        sleep(Duration::from_millis(10)).await;
    }
    assert!(path.exists(), "IPC socket was not created");
    (server, receiver)
}

async fn send_raw(path: &Path, payload: &[u8]) -> IpcResponse {
    let mut stream = UnixStream::connect(path).await.unwrap();
    stream.write_all(payload).await.unwrap();
    let mut reader = BufReader::new(stream);
    let mut response = String::new();
    reader.read_line(&mut response).await.unwrap();
    decode_response(&response).unwrap()
}

#[tokio::test]
async fn ipc_handles_commands_malformed_json_and_quit() {
    let dir = TestDir::new("ipc");
    let socket = dir.0.join("nested/orion.sock");
    let (server, events) = start_server(socket.clone()).await;

    assert_eq!(
        send_command(&socket, &IpcCommand::Ping).await.unwrap(),
        IpcResponse::Ok {
            message: Some("pong".into())
        }
    );
    let toast = IpcCommand::Toast {
        message: "Hola".into(),
        icon: Some("dialog-information".into()),
        duration_ms: None,
    };
    assert_eq!(
        send_command(&socket, &toast).await.unwrap(),
        IpcResponse::Ok { message: None }
    );
    assert_eq!(
        events.recv().await.unwrap(),
        ShellEvent::Toast(ToastMessage {
            title: "Hola".into(),
            icon: Some("dialog-information".into()),
            duration_ms: 1800,
        })
    );

    assert_eq!(
        send_command(&socket, &IpcCommand::WindowMenu)
            .await
            .unwrap(),
        IpcResponse::Ok { message: None }
    );
    assert!(matches!(
        events.recv().await.unwrap(),
        ShellEvent::ToggleWindowMenu(_)
    ));

    assert_eq!(
        send_raw(&socket, b"not-json\n").await,
        IpcResponse::Err {
            message: "invalid command".into()
        }
    );
    assert_eq!(
        send_command(&socket, &IpcCommand::Ping).await.unwrap(),
        IpcResponse::Ok {
            message: Some("pong".into())
        }
    );
    assert_eq!(
        send_command(&socket, &IpcCommand::Quit).await.unwrap(),
        IpcResponse::Ok { message: None }
    );
    assert_eq!(events.recv().await.unwrap(), ShellEvent::Quit);
    server.await.unwrap().unwrap();
    assert!(!socket.exists());
}

async fn assert_workspace_toast(language: Language, expected_title: &str) {
    let dir = TestDir::new("hyprland");
    let socket = dir.0.join(".socket2.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    let (sender, events) = async_channel::unbounded();
    let watcher = tokio::spawn(watch_workspaces(socket, language, sender));

    let (mut stream, _) = listener.accept().await.unwrap();
    stream
        .write_all(b"workspace>>4\nworkspacev2>>4,4\n")
        .await
        .unwrap();
    stream.shutdown().await.unwrap();

    let event = timeout(Duration::from_secs(1), events.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        event,
        ShellEvent::Toast(ToastMessage {
            title: expected_title.into(),
            icon: Some("view-grid-symbolic".into()),
            duration_ms: 1400,
        })
    );
    watcher.await.unwrap();
    assert!(events.is_empty(), "duplicate workspace event emitted");
}

#[tokio::test]
async fn hyprland_deduplicates_workspace_events_in_both_languages() {
    assert_workspace_toast(Language::En, "Desktop 4").await;
    assert_workspace_toast(Language::Es, "Escritorio 4").await;
}

#[tokio::test]
async fn hyprland_window_watcher_ignores_identical_snapshot_and_detects_geometry_change() {
    let dir = TestDir::new("window-watcher");
    let socket = dir.0.join(".socket.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    let initial = r#"{"address":"0x123","at":[10,20],"size":[300,200],"workspace":{"id":1},"floating":false,"fullscreen":0,"pinned":false}"#;
    let changed = r#"{"address":"0x123","at":[30,40],"size":[500,400],"workspace":{"id":1},"floating":false,"fullscreen":0,"pinned":false}"#;
    let responses = [initial, initial, changed];
    let server = tokio::spawn(async move {
        for response in responses {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = [0; 14];
            stream.read_exact(&mut request).await.unwrap();
            assert_eq!(&request, b"j/activewindow");
            stream.write_all(response.as_bytes()).await.unwrap();
            stream.shutdown().await.unwrap();
        }
    });

    let changed = timeout(Duration::from_secs(1), wait_for_window_change(socket))
        .await
        .unwrap();
    assert!(changed);
    server.await.unwrap();
}
