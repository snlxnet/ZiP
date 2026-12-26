use crate::tray::try_tray;
use std::{
    env,
    ffi::OsStr,
    fs::{self, File},
    io::{self, Cursor, Read},
    os::unix::process::ExitStatusExt,
    path::{Path, PathBuf},
    process::Command,
    thread,
};
use tiny_http::{Header, Method, Request};

mod tray;

type Response = tiny_http::Response<Cursor<Vec<u8>>>;

trait HttpThings {
    fn hopefully_add_header(self, header: &str, value: &str) -> Self;
}

impl HttpThings for Response {
    fn hopefully_add_header(self, header: &str, value: &str) -> Self {
        match Header::from_bytes(header, value) {
            Ok(header) => self.with_header(header),
            Err(()) => self,
        }
    }
}

trait GitCmd {
    fn git() -> Self;
    fn run_and_log(&mut self, dirs: &AppData, repo: &str);
}

impl GitCmd for Command {
    fn git() -> Self {
        Self::new("git")
    }
    fn run_and_log(&mut self, dirs: &AppData, repo: &str) {
        let out = self.current_dir(dirs.repos.join(&repo)).output();
        println!(
            "{} git add code {}",
            repo,
            match out {
                Ok(e) => e.status.into_raw(),
                Err(_) => 1,
            }
        );
    }
}

struct AppData {
    vault: PathBuf,
    repos: PathBuf,
}

fn main() -> io::Result<()> {
    let home = env::home_dir().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "Can't access the user's home directory",
        )
    })?;
    let dirs = AppData {
        vault: home.join("zip"),
        repos: home.join("repos"),
    };
    if fs::exists(&dirs.vault).is_ok_and(|v| !v) {
        fs::create_dir(&dirs.vault)?;
    }

    let server = thread::spawn(move || -> io::Result<()> {
        let server = match tiny_http::Server::http("0.0.0.0:4444") {
            Ok(s) => s,
            Err(why) => {
                eprintln!("{}", why.to_string());
                return Err(io::Error::last_os_error());
            }
        };

        loop {
            let Ok(mut req) = server.recv() else { continue };
            let res = handle(&mut req, &dirs).hopefully_add_header("Cache-Control", "no-cache");
            let _ = req.respond(res);
        }
    });

    if try_tray() == Ok(()) {
        Ok(())
    } else {
        println!("No system tray, running in foreground");
        server.join().unwrap_or(Ok(()))
    }
}

fn handle(req: &mut Request, dirs: &AppData) -> Response {
    let method = req.method();
    let url = req.url();
    let (path, params) = match url.split_once('?') {
        Some((path, params)) => (path, params),
        None => (url, ""),
    };

    match (method, path) {
        (Method::Get, "/") => Response::from_string(include_str!("index.html"))
            .hopefully_add_header("Content-Type", "text/html"),
        (Method::Get, "/next") => {
            let notes = sorted_note_names(&dirs.vault);

            let next_idx = match notes.iter().enumerate().find(|(_, name)| *name == params) {
                Some((idx, _)) => idx + 1,
                None => 0,
            };
            let default = "done!".to_string();
            let note = notes.get(next_idx).unwrap_or(&default);
            let body = fs::read_to_string(&dirs.vault.join(&note)).unwrap_or_default();
            Response::from_string(format!("{note}\n{body}"))
        }
        (Method::Get, "/prev") => {
            let notes = sorted_note_names(&dirs.vault);

            let current = match notes
                .iter()
                .enumerate()
                .rev()
                .find(|(_, name)| *name == params)
            {
                Some((idx, _)) => idx,
                None => notes.len(),
            };
            let default = "done!".to_string();
            let note = if current > 0 {
                notes.get(current - 1).unwrap_or(&default)
            } else {
                &default
            };
            let body = fs::read_to_string(dirs.vault.join(&note)).unwrap_or_default();
            Response::from_string(format!("{note}\n{body}"))
        }
        (Method::Post, "/git") => {
            let Some((repo, file)) = params.split_once('=') else {
                return Response::from_string("ERR").with_status_code(400);
            };
            let repo = repo.to_string();
            let file_src = file.to_string();
            let file = file
                .to_string()
                .replace(&repo, "")
                .replace('-', " ")
                .replace("  ", "")
                .replace(" .", ".")
                .trim()
                .replace(' ', "-");

            let mut message = String::new();
            let _ = req.as_reader().read_to_string(&mut message);

            let contents = fs::read_to_string(dirs.vault.join(&file_src)).unwrap_or_default();
            let _ = fs::write(dirs.repos.join(&repo).join(&file), contents);

            Command::git()
                .arg("add")
                .arg(&file)
                .run_and_log(dirs, &repo);
            Command::git()
                .arg("commit")
                .arg("-m")
                .arg(&message)
                .run_and_log(dirs, &repo);
            Command::git().arg("push").run_and_log(dirs, &repo);

            Response::from_string("GIT OK")
        }
        (Method::Get, path) => {
            let path = Path::new(&dirs.vault).join(&path[1..]);
            match File::open(&path) {
                Ok(mut file) => {
                    let mut buf = Vec::new();
                    match file.read_to_end(&mut buf) {
                        Ok(_) => Response::from_data(buf)
                            .hopefully_add_header("Content-Type", get_content_type(&path)),
                        Err(e) => Response::from_string(e.to_string()).with_status_code(500),
                    }
                }
                Err(e) => Response::from_string(e.to_string()).with_status_code(404),
            }
        }
        (Method::Put, path) => {
            let path = Path::new(&dirs.vault).join(&path[1..]);
            let mut buf = Vec::new();
            let _ = req.as_reader().read_to_end(&mut buf);
            match fs::write(path, buf) {
                Ok(()) => Response::from_string("OK"),
                Err(e) => Response::from_string(e.to_string()).with_status_code(500),
            }
        }
        (Method::Post, path) => {
            let path = Path::new(&dirs.vault).join(&path[1..]);
            let mut added = String::new();
            let _ = req.as_reader().read_to_string(&mut added);
            if fs::exists(&path).is_ok_and(|v| !v) {
                let _ = File::create_new(&path);
            }

            let mut lines: Vec<_> = fs::read_to_string(&path)
                .unwrap_or_default()
                .lines()
                .map(ToString::to_string)
                .collect();
            let len = lines.len();
            match lines.get_mut(len - 2) {
                Some(line) => line.push_str(&added),
                None => (),
            }
            lines.pop();

            let _ = fs::write(&path, lines.join("\n"));
            Response::from_string("OK")
        }
        _ => Response::from_string("Unsupported operation").with_status_code(400),
    }
}

fn get_content_type(path: &Path) -> &'static str {
    match path
        .extension()
        .unwrap_or_default()
        .to_str()
        .unwrap_or_default()
    {
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "html" => "text/html",
        _ => "text/plain; charset=utf8",
    }
}

fn sorted_note_names(vault: &Path) -> Vec<String> {
    let now = chrono::Local::now()
        .checked_add_days(chrono::Days::new(1))
        .unwrap_or_default() // yep
        .to_rfc3339();
    let (now, _time) = now.split_once('T').unwrap_or(("1970-01-01", "")); // yep x2
    let now = now.to_string();

    let Ok(notes) = fs::read_dir(vault) else {
        return Vec::new();
    };

    let notes: Vec<_> = notes
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| !path.is_dir())
        .map(|path| (path.clone(), fs::read_to_string(path).unwrap_or_default()))
        .collect();

    let mut notes: Vec<_> = notes
        .iter()
        .map(|(path, note)| (path, note.lines().last().unwrap_or_default()))
        .filter(|(_, meta)| &meta[5..8] == "zip")
        .map(|(path, meta)| {
            let date = &meta[9..19];
            format!(
                "{}-{}",
                date,
                path.file_name()
                    .unwrap_or_else(|| OsStr::new(""))
                    .to_str()
                    .unwrap_or_default()
                    .to_string()
            )
        })
        .filter(|date| date < &now)
        .collect();

    notes.sort();
    notes.iter().map(|name| name[11..].to_string()).collect()
}
