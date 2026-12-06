use serde::{Deserialize, Serialize};
use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum IpcCommand {
    Ping,
    Toggle,
    Launcher,
    Settings,
    WindowMenu,
    Expose,
    ReloadCss,
    Quit,
    Toast {
        message: String,
        icon: Option<String>,
        duration_ms: Option<u64>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum IpcResponse {
    Ok { message: Option<String> },
    Err { message: String },
}

pub fn encode_command(command: &IpcCommand) -> serde_json::Result<String> {
    serde_json::to_string(command)
}

pub fn decode_command(input: &str) -> serde_json::Result<IpcCommand> {
    serde_json::from_str(input)
}

pub fn encode_response(response: &IpcResponse) -> serde_json::Result<String> {
    serde_json::to_string(response)
}

pub fn decode_response(input: &str) -> serde_json::Result<IpcResponse> {
    serde_json::from_str(input)
}

pub fn default_socket_path() -> PathBuf {
    env::var_os("XDG_RUNTIME_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join("orion.sock")
}
