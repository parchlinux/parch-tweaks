use adw::prelude::*;
use gtk::{self, glib};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const COMMAND_TIMEOUT: Duration = Duration::from_secs(900);

#[derive(Clone)]
pub enum Step {
    Run {
        program: String,
        args: Vec<String>,
    },
    WriteFile {
        path: PathBuf,
        content: String,
        append: bool,
    },
    Move {
        from: PathBuf,
        to: PathBuf,
    },
    RemoveDir {
        path: PathBuf,
    },
    RemoveFile {
        path: PathBuf,
    },
}

impl Step {
    fn describe(&self) -> String {
        match self {
            Step::Run { program, args } => format!("$ {} {}", program, args.join(" ")),
            Step::WriteFile { path, .. } => format!("write {}", path.display()),
            Step::Move { from, to } => format!("move {} to {}", from.display(), to.display()),
            Step::RemoveDir { path } => format!("remove {}", path.display()),
            Step::RemoveFile { path } => format!("remove {}", path.display()),
        }
    }
}

enum Msg {
    Line(String),
    Done(bool),
}

pub fn run<F>(
    title: &str,
    parent: &impl IsA<gtk::Window>,
    steps: Vec<Step>,
    rollback: Vec<Step>,
    on_finish: F,
) where
    F: Fn(bool) + 'static,
{
    let header = adw::HeaderBar::builder()
        .title_widget(&gtk::Label::new(Some(title)))
        .build();

    let cancel_btn = gtk::Button::builder()
        .label("Cancel")
        .css_classes(["flat"])
        .build();
    header.pack_start(&cancel_btn);

    let window = gtk::Window::builder()
        .modal(true)
        .transient_for(parent)
        .default_width(700)
        .default_height(450)
        .build();
    window.set_titlebar(Some(&header));

    let buffer = gtk::TextBuffer::new(None);
    let text_view = gtk::TextView::builder()
        .buffer(&buffer)
        .editable(false)
        .monospace(true)
        .vexpand(true)
        .css_classes(["terminal"])
        .build();

    let scrolled = gtk::ScrolledWindow::builder()
        .child(&text_view)
        .vexpand(true)
        .build();

    window.set_child(Some(&scrolled));
    window.present();

    let (tx, rx) = mpsc::channel::<Msg>();
    let cancel = Arc::new(AtomicBool::new(false));
    let pid_slot = Arc::new(Mutex::new(None::<u32>));

    let cancel_ref = cancel.clone();
    let pid_ref = pid_slot.clone();
    cancel_btn.connect_clicked(move |button| {
        button.set_sensitive(false);
        cancel_ref.store(true, Ordering::SeqCst);
        if let Some(pid) = *pid_ref.lock().unwrap() {
            let _ = Command::new("kill")
                .args(["-TERM", &pid.to_string()])
                .status();
        }
    });

    let cancel_close = cancel.clone();
    window.connect_close_request(move |_| {
        cancel_close.store(true, Ordering::SeqCst);
        glib::Propagation::Proceed
    });

    let worker_tx = tx.clone();
    std::thread::spawn(move || {
        let mut ok = true;

        for step in &steps {
            worker_tx
                .send(Msg::Line(format!("{}\n", step.describe())))
                .ok();

            if let Err(error) = execute(step, &worker_tx, &cancel, &pid_slot) {
                worker_tx.send(Msg::Line(format!("{error}\n\n"))).ok();
                ok = false;
                break;
            }
        }

        if !ok && !rollback.is_empty() {
            worker_tx.send(Msg::Line("Rolling back.\n".into())).ok();
            for step in &rollback {
                worker_tx
                    .send(Msg::Line(format!("{}\n", step.describe())))
                    .ok();
                if let Err(error) = execute(step, &worker_tx, &cancel, &pid_slot) {
                    worker_tx
                        .send(Msg::Line(format!("Rollback failed: {error}\n")))
                        .ok();
                }
            }
        }

        worker_tx.send(Msg::Done(ok)).ok();
    });

    let buffer_ref = buffer.clone();
    let text_view_ref = text_view.clone();
    glib::timeout_add_local(Duration::from_millis(50), move || loop {
        match rx.try_recv() {
            Ok(Msg::Line(line)) => {
                let mut end = buffer_ref.end_iter();
                buffer_ref.insert(&mut end, &line);
                let mark = buffer_ref.create_mark(None, &buffer_ref.end_iter(), false);
                text_view_ref.scroll_to_mark(&mark, 0.0, false, 0.0, 0.0);
            }
            Ok(Msg::Done(ok)) => {
                cancel_btn.set_sensitive(false);
                on_finish(ok);
                return glib::ControlFlow::Break;
            }
            Err(mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
            Err(mpsc::TryRecvError::Disconnected) => return glib::ControlFlow::Break,
        }
    });
}

fn execute(
    step: &Step,
    tx: &mpsc::Sender<Msg>,
    cancel: &AtomicBool,
    pid_slot: &Mutex<Option<u32>>,
) -> Result<(), String> {
    if cancel.load(Ordering::SeqCst) {
        return Err("Cancelled.".into());
    }

    match step {
        Step::Run { program, args } => run_process(program, args, tx, cancel, pid_slot),
        Step::WriteFile {
            path,
            content,
            append,
        } => {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            let mut options = fs::OpenOptions::new();
            options.write(true).create(true);
            if *append {
                options.append(true);
            }
            use std::io::Write;
            options
                .open(path)
                .and_then(|mut file| file.write_all(content.as_bytes()))
                .map_err(|error| format!("{}: {error}", path.display()))
        }
        Step::Move { from, to } => {
            if !from.exists() {
                tx.send(Msg::Line(format!(
                    "{} does not exist, skipping.\n",
                    from.display()
                )))
                .ok();
                return Ok(());
            }
            if let Some(parent) = to.parent() {
                fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            if to.exists() {
                return Err(format!("{} already exists", to.display()));
            }
            fs::rename(from, to).map_err(|error| error.to_string())
        }
        Step::RemoveDir { path } => {
            if path.exists() {
                fs::remove_dir_all(path).map_err(|error| error.to_string())?;
            }
            Ok(())
        }
        Step::RemoveFile { path } => {
            if path.exists() {
                fs::remove_file(path).map_err(|error| error.to_string())?;
            }
            Ok(())
        }
    }
}

fn join_reader(handle: Option<std::thread::JoinHandle<()>>) {
    if let Some(handle) = handle {
        let _ = handle.join();
    }
}

fn run_process(
    program: &str,
    args: &[String],
    tx: &mpsc::Sender<Msg>,
    cancel: &AtomicBool,
    pid_slot: &Mutex<Option<u32>>,
) -> Result<(), String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("failed to start {program}: {error}"))?;

    if let Ok(mut slot) = pid_slot.lock() {
        *slot = Some(child.id());
    }

    let stderr_handle = child.stderr.take().map(|stderr| {
        let tx = tx.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                let _ = tx.send(Msg::Line(format!("{line}\n")));
            }
        })
    });

    let stdout_handle = child.stdout.take().map(|stdout| {
        let tx = tx.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _ = tx.send(Msg::Line(format!("{line}\n")));
            }
        })
    });

    let deadline = Instant::now() + COMMAND_TIMEOUT;
    let status = loop {
        if cancel.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            join_reader(stderr_handle);
            join_reader(stdout_handle);
            return Err("Cancelled.".into());
        }

        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(error) => return Err(error.to_string()),
        }

        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            join_reader(stderr_handle);
            join_reader(stdout_handle);
            return Err("Command timed out.".into());
        }

        std::thread::sleep(Duration::from_millis(50));
    };

    join_reader(stderr_handle);
    join_reader(stdout_handle);
    if let Ok(mut slot) = pid_slot.lock() {
        *slot = None;
    }

    match status.code() {
        Some(0) => {
            tx.send(Msg::Line("OK\n\n".into())).ok();
            Ok(())
        }
        Some(code) => Err(format!("Failed with exit code {code}.")),
        None => Err("Terminated by signal.".into()),
    }
}
