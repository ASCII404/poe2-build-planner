use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde_json::{json, Value};

use crate::paths::EnginePaths;
use crate::types::{CalcResult, ExportResult, ReadyInfo};

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("{0}")]
    Setup(String),
    #[error("couldn't start the engine: {0}")]
    Spawn(#[source] std::io::Error),
    #[error("the engine stopped unexpectedly{}", stderr_suffix(.0))]
    Crashed(String),
    #[error("the engine didn't answer within {0:?}")]
    Timeout(Duration),
    #[error("the engine failed to start: {0}")]
    StartupFailed(String),
    /// The engine answered with an error (bad PoB code, no build loaded...).
    /// The process is fine.
    #[error("{0}")]
    Request(String),
    #[error("unexpected answer from the engine: {0}")]
    Protocol(String),
}

fn stderr_suffix(s: &str) -> String {
    if s.is_empty() {
        String::new()
    } else {
        format!(". Last engine output:\n{s}")
    }
}

impl EngineError {
    /// True when the process is unusable and must be restarted.
    pub fn needs_restart(&self) -> bool {
        matches!(
            self,
            EngineError::Crashed(_) | EngineError::Timeout(_) | EngineError::Protocol(_)
        )
    }
}

const STDERR_KEEP: usize = 40;

/// A running engine process.
pub struct Engine {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<Value>,
    stderr_tail: Arc<Mutex<VecDeque<String>>>,
    next_id: u64,
    ready: ReadyInfo,
}

impl Engine {
    /// Starts the engine and waits until PoB has loaded.
    pub fn start(paths: &EnginePaths, startup_timeout: Duration) -> Result<Engine, EngineError> {
        paths.check().map_err(EngineError::Setup)?;

        let mut cmd = Command::new(&paths.host_exe);
        cmd.arg("--bridge")
            .arg(&paths.bridge)
            .arg("--pob")
            .arg(&paths.pob_dir)
            .arg("--lua-dir")
            .arg(&paths.lua_dir)
            // Stable runs PoB2 as released; our own rules run on Beta only.
            .env("POB_ENGINE_CHANNEL", paths.channel().id())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = cmd.spawn().map_err(EngineError::Spawn)?;
        let stdin = child.stdin.take().expect("piped stdin");
        let stdout = child.stdout.take().expect("piped stdout");
        let stderr = child.stderr.take().expect("piped stderr");

        // stdout: protocol lines. Anything that isn't a JSON object is noise.
        let (tx, rx) = mpsc::channel();
        thread::Builder::new()
            .name("pob-engine-stdout".into())
            .spawn(move || {
                for line in BufReader::new(stdout).lines() {
                    let Ok(line) = line else { break };
                    let trimmed = line.trim();
                    if !trimmed.starts_with('{') {
                        continue;
                    }
                    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
                        if tx.send(v).is_err() {
                            break;
                        }
                    }
                }
            })
            .map_err(EngineError::Spawn)?;

        // stderr: PoB's console output. Keep the tail for error messages.
        let stderr_tail = Arc::new(Mutex::new(VecDeque::with_capacity(STDERR_KEEP)));
        let tail = stderr_tail.clone();
        thread::Builder::new()
            .name("pob-engine-stderr".into())
            .spawn(move || {
                for line in BufReader::new(stderr).lines() {
                    let Ok(line) = line else { break };
                    let mut t = tail.lock().unwrap();
                    if t.len() == STDERR_KEEP {
                        t.pop_front();
                    }
                    t.push_back(line);
                }
            })
            .map_err(EngineError::Spawn)?;

        let mut engine = Engine {
            child,
            stdin,
            lines: rx,
            stderr_tail,
            next_id: 1,
            ready: ReadyInfo {
                pob_version: String::new(),
                bridge_version: 0,
                game_version: None,
            },
        };

        loop {
            let msg = match engine.lines.recv_timeout(startup_timeout) {
                Ok(m) => m,
                Err(RecvTimeoutError::Timeout) => {
                    engine.kill();
                    return Err(EngineError::Timeout(startup_timeout));
                }
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(EngineError::StartupFailed(engine.stderr_text()));
                }
            };
            match msg.get("event").and_then(Value::as_str) {
                Some("ready") => {
                    engine.ready = serde_json::from_value(msg)
                        .map_err(|e| EngineError::Protocol(e.to_string()))?;
                    return Ok(engine);
                }
                Some("fatal") => {
                    let err = msg
                        .get("error")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown error");
                    engine.kill();
                    return Err(EngineError::StartupFailed(err.to_string()));
                }
                _ => continue,
            }
        }
    }

    pub fn ready(&self) -> &ReadyInfo {
        &self.ready
    }

    pub fn is_alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    fn stderr_text(&self) -> String {
        self.stderr_tail
            .lock()
            .unwrap()
            .iter()
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Sends one request and waits for its answer.
    pub fn request(
        &mut self,
        cmd: &str,
        mut body: Value,
        timeout: Duration,
    ) -> Result<Value, EngineError> {
        let id = self.next_id;
        self.next_id += 1;
        if !body.is_object() {
            body = json!({});
        }
        body["id"] = json!(id);
        body["cmd"] = json!(cmd);
        let mut line =
            serde_json::to_string(&body).map_err(|e| EngineError::Protocol(e.to_string()))?;
        line.push('\n');
        if self
            .stdin
            .write_all(line.as_bytes())
            .and_then(|_| self.stdin.flush())
            .is_err()
        {
            return Err(EngineError::Crashed(self.stderr_text()));
        }
        loop {
            let msg = match self.lines.recv_timeout(timeout) {
                Ok(m) => m,
                Err(RecvTimeoutError::Timeout) => return Err(EngineError::Timeout(timeout)),
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(EngineError::Crashed(self.stderr_text()))
                }
            };
            // Skip answers to earlier requests that timed out, and events.
            if msg.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if msg.get("ok").and_then(Value::as_bool) == Some(true) {
                return Ok(msg.get("result").cloned().unwrap_or(Value::Null));
            }
            let err = msg
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or("unknown engine error");
            return Err(EngineError::Request(err.to_string()));
        }
    }

    fn typed<T: DeserializeOwned>(
        &mut self,
        cmd: &str,
        body: Value,
        timeout: Duration,
    ) -> Result<T, EngineError> {
        let v = self.request(cmd, body, timeout)?;
        serde_json::from_value(v).map_err(|e| EngineError::Protocol(format!("{cmd}: {e}")))
    }

    pub fn ping(&mut self, timeout: Duration) -> Result<(), EngineError> {
        self.request("ping", json!({}), timeout).map(|_| ())
    }

    pub fn load_pob_code(
        &mut self,
        code: &str,
        timeout: Duration,
    ) -> Result<CalcResult, EngineError> {
        self.typed("load_build", json!({ "pob_code": code }), timeout)
    }

    pub fn load_pob_xml(
        &mut self,
        xml: &str,
        timeout: Duration,
    ) -> Result<CalcResult, EngineError> {
        self.typed("load_build", json!({ "pob_xml": xml }), timeout)
    }

    pub fn calculate(&mut self, timeout: Duration) -> Result<CalcResult, EngineError> {
        self.typed("calculate", json!({}), timeout)
    }

    pub fn export_pob_code(&mut self, timeout: Duration) -> Result<ExportResult, EngineError> {
        self.typed("export_pob_code", json!({}), timeout)
    }

    /// Asks the engine to exit, then makes sure it has.
    pub fn quit(&mut self) {
        let _ = self.request("quit", json!({}), Duration::from_secs(2));
        for _ in 0..20 {
            if !self.is_alive() {
                return;
            }
            thread::sleep(Duration::from_millis(50));
        }
        self.kill();
    }

    pub fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        if self.is_alive() {
            self.kill();
        }
    }
}
