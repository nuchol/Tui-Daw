use std::sync::Mutex;

#[derive(Clone, Copy)]
pub enum LogLevel {
    INFO,
    WARN,
    ERROR,
}

const HIST_LEN: usize = 1024;
static LOGS: Mutex<[Option<(String, LogLevel)>; HIST_LEN]> = Mutex::new([const { None }; HIST_LEN]);
static LOG_INDEX: Mutex<usize> = Mutex::new(0);

pub fn log(message: impl Into<String>, level: LogLevel) {
    let mut data = LOGS.lock().unwrap();
    let mut index = LOG_INDEX.lock().unwrap();
    if *index >= HIST_LEN { *index = 0; } else { *index += 1; }
    data[*index] = Some((message.into(), level));
}

pub fn current() -> Option<(String, LogLevel)> {
    let data = LOGS.lock().unwrap();
    let index = LOG_INDEX.lock().unwrap();
    data[*index].clone()
}

pub fn clear_log() {
    let mut data = LOGS.lock().unwrap();
    *data = [const { None }; HIST_LEN];
}
