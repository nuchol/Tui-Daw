use std::{collections::VecDeque, sync::Mutex};
use chrono::{DateTime, Local};

#[derive(Clone, Copy)]
pub enum LogLevel {
    INFO,
    WARN,
    ERROR,
}

const HIST_LEN: usize = 1024;

#[derive(Clone)]
pub struct LogData {
    pub msg: String,
    pub level: LogLevel,
    pub timestamp: DateTime<Local>
}

impl LogData {
    pub fn new(msg: String, level: LogLevel, timestamp: DateTime<Local>) -> Self {
        Self { msg, level, timestamp}
    }
}

static LOGS: Mutex<VecDeque<LogData>> = Mutex::new(VecDeque::new());

pub fn log(message: impl Into<String>, level: LogLevel) {
    let mut logs = LOGS.lock().unwrap();
    if logs.len() == HIST_LEN { logs.pop_front(); }
    logs.push_back(LogData::new(message.into(), level, Local::now()));
}

pub fn last() -> Option<LogData> {
    let logs = LOGS.lock().unwrap();
    logs.iter().last().cloned()
}

pub fn with_logs<R>(f: impl FnOnce(&VecDeque<LogData>) -> R) -> R {
    let logs = LOGS.lock().unwrap();
    f(&logs)
}

pub fn clear_log() {
    let mut logs = LOGS.lock().unwrap();
    *logs = VecDeque::new();
}
