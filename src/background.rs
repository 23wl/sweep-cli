use std::{
    io,
    path::PathBuf,
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread,
    time::{Duration, Instant},
};
use sweep::{Plan, Rules, Watch};

enum Command {
    Configure(PathBuf, bool, Rules),
    Start(Watch),
    Toggle,
    Stop(Sender<()>),
    Quit,
}
pub enum Event {
    Running(bool),
    Moves(io::Result<usize>),
}
pub struct Background {
    commands: Sender<Command>,
    pub events: Receiver<Event>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Background {
    pub fn new(ctx: eframe::egui::Context) -> Self {
        let (commands, rx) = mpsc::channel();
        let (tx, events) = mpsc::channel();
        let worker = thread::spawn(move || {
            let mut watch: Option<Watch> = None;
            let mut root = PathBuf::new();
            let mut dated = false;
            let mut rules = Rules::default();
            loop {
                let event = match rx.recv_timeout(Duration::from_millis(500)) {
                    Ok(Command::Configure(path, date, r)) => {
                        root = path;
                        dated = date;
                        rules = r;
                        continue;
                    }
                    Ok(Command::Start(w)) => {
                        watch = Some(w);
                        continue;
                    }
                    Ok(Command::Toggle) => {
                        if watch.take().is_some() {
                            Event::Running(false)
                        } else {
                            match Plan::scan(&root, dated, &rules) {
                                Ok(p) => {
                                    watch = Some(Watch::start(&p));
                                    Event::Running(true)
                                }
                                Err(e) => Event::Moves(Err(e)),
                            }
                        }
                    }
                    Ok(Command::Stop(done)) => {
                        watch = None;
                        let _ = done.send(());
                        continue;
                    }
                    Ok(Command::Quit) | Err(RecvTimeoutError::Disconnected) => break,
                    Err(RecvTimeoutError::Timeout) => {
                        let Some(w) = &mut watch else { continue };
                        match w.poll(dated, &rules, Instant::now()) {
                            Ok(0) => continue,
                            Err(e) => {
                                watch = None;
                                Event::Moves(Err(e))
                            }
                            result => Event::Moves(result),
                        }
                    }
                };
                if tx.send(event).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });
        Self {
            commands,
            events,
            worker: Some(worker),
        }
    }
    pub fn configure(&self, path: PathBuf, dated: bool, rules: Rules) {
        let _ = self.commands.send(Command::Configure(path, dated, rules));
    }
    pub fn start(&self, plan: &Plan) {
        let _ = self.commands.send(Command::Start(Watch::start(plan)));
    }
    #[cfg(windows)]
    pub fn toggle_callback(&self) -> impl Fn() + Send + Sync + use<> {
        let tx = self.commands.clone();
        move || {
            let _ = tx.send(Command::Toggle);
        }
    }
    // Wait for any move already in progress before changing targets or undoing.
    pub fn stop(&self) {
        let (tx, rx) = mpsc::channel();
        let _ = self.commands.send(Command::Stop(tx));
        let _ = rx.recv();
        while self.events.try_recv().is_ok() {}
    }
}
impl Drop for Background {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::Quit);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
