use chrono::{DateTime, Local, NaiveTime};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, io, path::Path};

pub fn now() -> i64 {
    Local::now().timestamp_millis()
}
pub fn local(t: i64) -> DateTime<Local> {
    DateTime::from_timestamp_millis(t)
        .unwrap_or_default()
        .with_timezone(&Local)
}
pub fn duration(sec: i64) -> String {
    format!("{:02}:{:02}", sec / 60, sec % 60)
}
pub fn id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Config {
    pub interval: i64,
    pub delay: i64,
    pub target: i64,
    pub big: bool,
    pub sound: bool,
    pub from: String,
    pub until: String,
    pub custom: String,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            interval: 45,
            delay: 5,
            target: 60,
            big: true,
            sound: true,
            from: "00:00".into(),
            until: "00:00".into(),
            custom: String::new(),
        }
    }
}
impl Config {
    pub fn allowed(&self, t: &str) -> bool {
        let (a, b) = (self.from.as_str(), self.until.as_str());
        if a < b {
            a <= t && t < b
        } else {
            a <= t || t < b
        }
    }
    pub fn valid(&self) -> bool {
        [&self.from, &self.until]
            .iter()
            .all(|v| v.len() == 5 && NaiveTime::parse_from_str(v, "%H:%M").is_ok())
            && (1..=720).contains(&self.interval)
            && (1..=120).contains(&self.delay)
            && (5..=3600).contains(&self.target)
    }
}

#[derive(Default, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Entry {
    pub id: String,
    pub time: i64,
    pub skipped: bool,
    pub name: String,
    pub reps: u32,
    pub seconds: i64,
    pub note: String,
}
#[derive(Default, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Connection {
    pub url: String,
    pub key: String,
    pub email: String,
}
#[derive(Deserialize, Serialize)]
pub struct State {
    pub cfg: Config,
    pub due: i64,
    pub paused: i64,
    pub entries: Vec<Entry>,
    #[serde(default)]
    pub connection: Connection,
    #[serde(default)]
    pub pending: HashMap<String, Vec<Entry>>,
}
impl Default for State {
    fn default() -> Self {
        let cfg = Config::default();
        Self {
            due: now() + cfg.interval * 60000,
            cfg,
            paused: 0,
            entries: vec![],
            connection: Connection::default(),
            pending: HashMap::new(),
        }
    }
}
impl State {
    pub fn load(path: &Path) -> io::Result<Self> {
        let bytes = match fs::read(path) {
            Ok(x) => x,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e),
        };
        let mut state: Self = serde_json::from_slice(&bytes)?;
        if !state.cfg.valid() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        for row in &mut state.entries {
            if row.id.is_empty() {
                row.id = id()
            }
        }
        Ok(state)
    }
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let tmp = path.with_extension("json.tmp");
        let mut out = std::io::BufWriter::new(fs::File::create(&tmp)?);
        serde_json::to_writer(&mut out, self)?;
        use std::io::Write;
        out.flush()?;
        out.get_ref().sync_all()?;
        drop(out);
        fs::rename(tmp, path)
    }
    pub fn pause(&mut self, t: i64) {
        if self.paused > 0 {
            self.due = t + self.paused;
            self.paused = 0
        } else {
            self.paused = (self.due - t).max(1000)
        }
    }
    pub fn schedule(&mut self, t: i64, minutes: i64) {
        self.due = t + minutes * 60000;
        if self.paused > 0 {
            self.paused = minutes * 60000
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overnight() {
        let c = Config {
            from: "23:00".into(),
            until: "01:00".into(),
            ..Config::default()
        };
        assert!(
            c.allowed("23:00") && c.allowed("00:40") && !c.allowed("01:00") && !c.allowed("21:30")
        );
        assert!(Config::default().allowed("00:00"))
    }
    #[test]
    fn old_journal() {
        let p = std::env::temp_dir().join(format!("{}.json", id()));
        fs::write(&p,r#"{"cfg":{"interval":20},"due":50000,"paused":0,"entries":[{"time":1,"skipped":true},{"time":0,"name":"Отжимания","reps":13,"note":"","seconds":44}],"pending":{"a":[{"id":"test","time":2,"skipped":true}]}}"#).unwrap();
        let mut s = State::load(&p).unwrap();
        s.pause(10000);
        s.pause(60000);
        assert_eq!(s.due, 100000);
        s.save(&p).unwrap();
        let loaded = State::load(&p).unwrap();
        assert_eq!(loaded.entries[0].id, s.entries[0].id);
        assert_eq!(loaded.entries[1].reps, 13);
        assert_eq!(loaded.pending["a"].len(), 1);
        fs::remove_file(p).unwrap()
    }
}
