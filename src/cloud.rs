use crate::model::*;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde_json::{json, Value};
use std::{
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};
use ureq::{Agent, AgentBuilder, Request, Response};

type Result<T> = std::result::Result<T, &'static str>;
pub struct Session {
    pub user: String,
    access: String,
    refresh: String,
    expires: i64,
    conn: Connection,
}
impl Connection {
    pub fn valid(&self) -> bool {
        let host = self
            .url
            .strip_prefix("https://")
            .and_then(|s| s.strip_suffix(".supabase.co"))
            .unwrap_or_default();
        let publish = self.key.strip_prefix("sb_publishable_").is_some_and(|k| {
            !k.is_empty()
                && k.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        });
        let anon = self
            .key
            .split('.')
            .nth(1)
            .and_then(|v| URL_SAFE_NO_PAD.decode(v).ok())
            .and_then(|v| serde_json::from_slice::<Value>(&v).ok())
            .is_some_and(|v| v["role"] == "anon")
            && self.key.split('.').count() == 3;
        !host.is_empty()
            && host.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            && (publish || anon)
    }
}
fn client() -> Agent {
    AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(15))
        .build()
}
fn response(r: std::result::Result<Response, ureq::Error>) -> Result<Response> {
    match r {
        Ok(r) if (200..300).contains(&r.status()) => Ok(r),
        Err(ureq::Error::Status(429, _)) => Err("Слишком много запросов. Повтори позже."),
        Err(ureq::Error::Status(401, _)) => Err("Проверь публичный ключ или войди заново."),
        Err(ureq::Error::Status(_, r)) if r.get_url().contains("/auth/") => {
            Err("Проверь email, пароль и подтверждение почты.")
        }
        Err(ureq::Error::Status(..)) => Err("Проверь movetime.sql и Exposed schemas."),
        _ => Err("Нет связи с Supabase. Проверь адрес и интернет."),
    }
}
fn auth(c: &Connection, route: &str, body: Value) -> Result<Value> {
    response(
        client()
            .post(&format!("{}/auth/v1/{route}", c.url))
            .set("apikey", &c.key)
            .send_json(body),
    )?
    .into_json()
    .map_err(|_| "Ошибка ответа Supabase.")
}
impl Session {
    fn tokens(&mut self, data: Value) -> Result<()> {
        let error = "Войди в аккаунт повторно.";
        let uid = data["user"]["id"].as_str().ok_or(error)?;
        let user = format!("{}|{}", self.conn.url, uid);
        if !self.user.is_empty() && user != self.user {
            return Err(error);
        }
        self.access = data["access_token"].as_str().ok_or(error)?.into();
        self.refresh = data["refresh_token"].as_str().ok_or(error)?.into();
        self.user = user;
        self.expires = now() + data["expires_in"].as_i64().unwrap_or(3600) * 1000;
        Ok(())
    }
    fn request(&mut self, a: &Agent, method: &str, q: &str) -> Result<Request> {
        if now() + 60000 >= self.expires {
            let data = auth(
                &self.conn,
                "token?grant_type=refresh_token",
                json!({"refresh_token":self.refresh}),
            )?;
            self.tokens(data)?;
        }
        Ok(
            a.request(method, &format!("{}/rest/v1/entries?{q}", self.conn.url))
                .set("apikey", &self.conn.key)
                .set("Authorization", &format!("Bearer {}", self.access))
                .set("Accept-Profile", "movetime"),
        )
    }
    fn sync(&mut self, queue: &[Entry], known: Option<usize>) -> Result<Option<Vec<Entry>>> {
        let a = client();
        for batch in queue.chunks(200) {
            response(
                self.request(&a, "POST", "on_conflict=user_id,id")?
                    .set("Content-Profile", "movetime")
                    .set("Prefer", "resolution=ignore-duplicates,return=minimal")
                    .send_json(batch),
            )?;
        }
        // The API is append-only. Avoid downloading an unchanged journal every minute.
        if let Some(n) = known.filter(|_| queue.is_empty()) {
            let r = response(
                self.request(&a, "HEAD", "select=id&limit=1")?
                    .set("Prefer", "count=exact")
                    .call(),
            )?;
            if r.header("Content-Range")
                .and_then(|h| h.split('/').next_back()?.parse::<usize>().ok())
                == Some(n)
            {
                return Ok(None);
            }
        }
        let mut rows = Vec::new();
        let mut cursor = String::new();
        loop {
            let query = format!(
                "select=id,time,skipped,name,reps,seconds,note&order=id.asc&limit=500{cursor}"
            );
            let batch: Vec<Entry> = response(self.request(&a, "GET", &query)?.call())?
                .into_json()
                .map_err(|_| "Не удалось прочитать журнал.")?;
            let Some(last) = batch.last() else { break };
            let next = format!("&id=gt.{}", last.id);
            if next == cursor {
                return Err("Проверь схему журнала.");
            }
            cursor = next;
            rows.extend(batch);
        }
        rows.sort_unstable_by_key(|e| std::cmp::Reverse(e.time));
        Ok(Some(rows))
    }
}
pub enum Reply {
    Login(Result<Option<Session>>),
    Sync(Session, usize, Result<Option<Vec<Entry>>>),
}
#[derive(Default)]
pub struct Cloud {
    pub status: String,
    pub password: String,
    pub rows: Vec<Entry>,
    pub owner: Option<String>,
    session: Option<Session>,
    rx: Option<Receiver<Reply>>,
    next: i64,
    loaded: bool,
}
impl Cloud {
    pub fn busy(&self) -> bool {
        self.rx.is_some()
    }
    fn run(&mut self, ctx: &egui::Context, f: impl FnOnce() -> Reply + Send + 'static) {
        let ctx = ctx.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        thread::spawn(move || {
            let _ = tx.send(f());
            ctx.request_repaint();
        });
    }
    pub fn login(&mut self, ctx: &egui::Context, c: Connection, signup: bool) {
        if !c.valid() {
            self.status = "Укажи HTTPS Project URL и ключ publishable или anon.".into();
            return;
        }
        let password = std::mem::take(&mut self.password);
        self.status = "Подключение…".into();
        self.run(ctx, move || {
            Reply::Login((|| {
                let data = auth(
                    &c,
                    if signup {
                        "signup"
                    } else {
                        "token?grant_type=password"
                    },
                    json!({"email":c.email,"password":password}),
                )?;
                if signup && data["access_token"].is_null() {
                    return Ok(None);
                }
                let mut s = Session {
                    user: String::new(),
                    conn: c,
                    access: String::new(),
                    refresh: String::new(),
                    expires: 0,
                };
                s.tokens(data)?;
                Ok(Some(s))
            })())
        })
    }
    pub fn logout(&mut self) {
        if let Some(s) = self.session.take() {
            thread::spawn(move || {
                let _ = client()
                    .post(&format!("{}/auth/v1/logout?scope=local", s.conn.url))
                    .set("apikey", &s.conn.key)
                    .set("Authorization", &format!("Bearer {}", s.access))
                    .call();
            });
        }
        *self = Self::default()
    }
    pub fn enqueue(&mut self, state: &mut State, e: Entry) {
        if let Some(owner) = &self.owner {
            state
                .pending
                .entry(owner.clone())
                .or_default()
                .push(e.clone());
            self.rows.insert(0, e);
            self.next = 0;
        } else {
            state.entries.insert(0, e)
        }
    }
    pub fn import(&mut self, state: &mut State) {
        let Some(owner) = &self.owner else { return };
        let ids: std::collections::HashSet<_> = self.rows.iter().map(|e| e.id.clone()).collect();
        let pending = state.pending.entry(owner.clone()).or_default();
        for e in &state.entries {
            if !ids.contains(&e.id) {
                pending.push(e.clone());
                self.rows.push(e.clone())
            }
        }
        self.rows
            .sort_unstable_by_key(|e| std::cmp::Reverse(e.time));
        self.next = 0;
    }
    pub fn trigger(&mut self) {
        self.next = 0
    }
    pub fn poll(&mut self, ctx: &egui::Context, state: &mut State) -> bool {
        let mut changed = false;
        if let Some(rx) = &self.rx {
            let reply = match rx.try_recv() {
                Ok(r) => r,
                Err(mpsc::TryRecvError::Empty) => return false,
                Err(_) => {
                    self.logout();
                    self.status = "Ошибка соединения. Войди повторно.".into();
                    return false;
                }
            };
            self.rx = None;
            match reply {
                Reply::Login(Ok(Some(s))) => {
                    self.owner = Some(s.user.clone());
                    self.rows = state.pending.get(&s.user).cloned().unwrap_or_default();
                    self.rows.reverse();
                    self.session = Some(s);
                    self.next = 0;
                    changed = true
                }
                Reply::Login(Ok(None)) => {
                    self.status = "Подтверди email по ссылке из письма и войди.".into();
                    changed = true
                }
                Reply::Login(Err(err)) => self.status = err.into(),
                Reply::Sync(s, n, result) => {
                    let q = state.pending.entry(s.user.clone()).or_default();
                    self.session = Some(s);
                    self.next = now() + 60000;
                    match result {
                        Ok(data) => {
                            q.drain(..n);
                            changed = n > 0;
                            if let Some(mut rows) = data {
                                let ids: std::collections::HashSet<_> =
                                    q.iter().map(|e| &e.id).collect();
                                rows.retain(|e| !ids.contains(&e.id));
                                rows.extend(q.iter().cloned());
                                rows.sort_unstable_by_key(|e| std::cmp::Reverse(e.time));
                                self.rows = rows;
                                self.loaded = true
                            }
                            if !q.is_empty() {
                                self.next = 0
                            }
                            self.status = format!(
                                "Синхронизировано в {}  ·  Записей: {}",
                                chrono::Local::now().format("%H:%M"),
                                self.rows.len()
                            )
                        }
                        Err(e) => {
                            self.status =
                                format!("{e} В очереди: {}. Повтор через минуту.", q.len())
                        }
                    }
                }
            }
        }
        if now() >= self.next {
            if let Some(mut s) = self.session.take() {
                let queue = state.pending.get(&s.user).cloned().unwrap_or_default();
                let known = self.loaded.then_some(self.rows.len());
                self.status = "Синхронизация…".into();
                self.run(ctx, move || {
                    let result = s.sync(&queue, known);
                    Reply::Sync(s, queue.len(), result)
                });
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guard_project_and_public_key() {
        let mut c = Connection {
            url: "https://example.supabase.co".into(),
            key: "sb_publishable_example".into(),
            email: String::new(),
        };
        assert!(c.valid());
        c.key = "sb_secret_invalid".into();
        assert!(!c.valid());
        c.key = format!("a.{}.b", URL_SAFE_NO_PAD.encode(br#"{"role":"anon"}"#));
        assert!(c.valid());
        c.url = "https://example.org/path.supabase.co".into();
        assert!(!c.valid());
    }
    #[test]
    fn scoped_import_and_offline_queue() {
        let mut state = State::default();
        state.entries.push(Entry {
            id: id(),
            note: "local".into(),
            ..Default::default()
        });
        let mut c = Cloud {
            owner: Some("one".into()),
            ..Default::default()
        };
        c.import(&mut state);
        c.import(&mut state);
        assert_eq!(state.pending["one"].len(), 1);
        c.logout();
        c.owner = Some("two".into());
        c.enqueue(
            &mut state,
            Entry {
                id: id(),
                note: "two".into(),
                ..Default::default()
            },
        );
        assert_eq!(state.pending["two"].len(), 1);
        assert_eq!(state.pending["one"][0].note, "local");
        assert_eq!(state.entries.len(), 1);
        assert_eq!(c.rows.len(), 1);
    }
    #[test]
    fn sync_contract() {
        use std::{
            io::{BufRead, BufReader, Read, Write},
            net::TcpListener,
        };
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", server.local_addr().unwrap());
        let worker = thread::spawn(move || {
            for i in 0..5 {
                let (socket, _) = server.accept().unwrap();
                let mut reader = BufReader::new(socket);
                let mut headers = String::new();
                while !headers.ends_with("\r\n\r\n") {
                    assert!(reader.read_line(&mut headers).unwrap() > 0)
                }
                let headers = headers.to_lowercase();
                let len = headers
                    .lines()
                    .find_map(|l| l.strip_prefix("content-length: "))
                    .unwrap_or("0")
                    .parse()
                    .unwrap();
                let mut buf = vec![0; len];
                reader.read_exact(&mut buf).unwrap();
                assert!(headers.contains("apikey: example"));
                if i != 0 {
                    assert!(headers.contains("authorization: bearer access"));
                    assert!(headers.contains("accept-profile: movetime"))
                }
                let body = match i {
                    0 => {
                        assert!(headers.contains("grant_type=refresh_token"));
                        r#"{"access_token":"access","refresh_token":"next","user":{"id":"u"}}"#
                    }
                    1 => {
                        assert!(headers.contains("content-profile: movetime"));
                        assert!(headers.contains("ignore-duplicates"));
                        assert_eq!(
                            serde_json::from_slice::<Value>(&buf).unwrap()[0]["id"],
                            "row"
                        );
                        ""
                    }
                    2 => r#"[{"id":"row","time":100,"skipped":true}]"#,
                    3 => {
                        assert!(headers.contains("id=gt.row"));
                        "[]"
                    }
                    _ => {
                        assert!(headers.starts_with("head "));
                        ""
                    }
                };
                write!(reader.get_mut(),"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Range: 0-0/1\r\nContent-Length: {}\r\n\r\n{}",body.len(),body).unwrap();
            }
        });
        let mut s = Session {
            conn: Connection {
                url,
                key: "example".into(),
                email: String::new(),
            },
            user: String::new(),
            access: String::new(),
            refresh: "old".into(),
            expires: 0,
        };
        let got = s
            .sync(
                &[Entry {
                    id: "row".into(),
                    ..Default::default()
                }],
                None,
            )
            .unwrap()
            .unwrap();
        assert!(got[0].skipped);
        assert!(s.sync(&[], Some(1)).unwrap().is_none());
        assert_eq!(s.refresh, "next");
        worker.join().unwrap();
    }
}
