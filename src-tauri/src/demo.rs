
use serde_json::json;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

use crate::store::Store;

const GB: f64 = 1024.0 * 1024.0 * 1024.0;
const MB: f64 = 1024.0 * 1024.0;
pub const RESOURCES_SIZE: f64 = 1.84 * GB;

const FILES: [&str; 6] = [
    "client_resources/packages.rpf",
    "dlcpacks/nova_vehicles.rpf",
    "dlcpacks/nova_clothes.rpf",
    "client_resources/maps/mirage.ymap",
    "client_resources/ui/hud.pak",
    "dlcpacks/nova_interiors.rpf",
];

pub struct Rng(u64);

impl Rng {
    pub fn new() -> Self {
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(7);
        Self(seed | 1)
    }

    pub fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[derive(Default)]
pub struct Game {
    run: Arc<AtomicU64>,
    paused: Arc<AtomicBool>,
    phase: Arc<Mutex<&'static str>>,
}

struct Job {
    id: u64,
    run: Arc<AtomicU64>,
    paused: Arc<AtomicBool>,
    phase: Arc<Mutex<&'static str>>,
    app: AppHandle,
}

impl Job {
    fn alive(&self) -> bool {
        self.run.load(Ordering::SeqCst) == self.id
    }

    fn tick(&self, ms: u64) -> bool {
        let mut left = ms as i64;
        while left > 0 {
            if !self.alive() {
                return false;
            }
            thread::sleep(Duration::from_millis(50));
            if !self.paused.load(Ordering::SeqCst) {
                left -= 50;
            }
        }
        self.alive()
    }

    fn phase(&self, p: &'static str) {
        *self.phase.lock().unwrap() = p;
        let _ = self.app.emit("game:phase", json!({ "phase": p }));
    }

    fn progress(&self, done: f64, total: f64, speed: f64, file: &str, files: (u32, u32)) {
        let _ = self.app.emit(
            "game:progress",
            json!({ "done": done, "total": total, "speed": speed, "file": file, "files": [files.0, files.1] }),
        );
    }

    fn download(&self) -> bool {
        self.phase("downloading");
        let mut rng = Rng::new();
        let mut done = 0.0;
        let mut speed = 96.0 * MB;
        while done < RESOURCES_SIZE {
            if !self.tick(100) {
                return false;
            }
            speed = (speed + (rng.next() - 0.45) * 12.0 * MB).clamp(58.0 * MB, 168.0 * MB);
            done = (done + speed * 0.1).min(RESOURCES_SIZE);
            let ratio = done / RESOURCES_SIZE;
            let file = FILES[((ratio * FILES.len() as f64) as usize).min(FILES.len() - 1)];
            self.progress(done, RESOURCES_SIZE, speed, file, ((ratio * 412.0) as u32, 412));
        }
        true
    }

    fn verify(&self, total: u32, label: &str) -> bool {
        self.phase("verifying");
        let mut i = 0;
        while i <= total {
            if !self.tick(40) {
                return false;
            }
            self.progress(i as f64, total as f64, 0.0, label, (i, total));
            i += 7;
        }
        true
    }
}

impl Game {
    fn job(&self, app: &AppHandle) -> Job {
        let id = self.run.fetch_add(1, Ordering::SeqCst) + 1;
        self.paused.store(false, Ordering::SeqCst);
        Job {
            id,
            run: self.run.clone(),
            paused: self.paused.clone(),
            phase: self.phase.clone(),
            app: app.clone(),
        }
    }

    pub fn phase(&self) -> &'static str {
        *self.phase.lock().unwrap()
    }

    pub fn play(&self, app: &AppHandle, server: String) {
        let job = self.job(app);
        thread::spawn(move || {
            job.phase("checking");
            if !job.tick(900) {
                return;
            }
            let store = job.app.state::<Store>();
            if !store.read(|d| d.installed) {
                if !job.download() || !job.verify(412, "Проверка целостности") {
                    return;
                }
                store.write(|d| d.installed = true);
            }
            job.phase("launching");
            if !job.tick(2200) {
                return;
            }
            let _ = job.app.emit("game:launched", json!({ "server": server }));
            job.phase("running");
        });
    }

    pub fn repair(&self, app: &AppHandle) {
        let job = self.job(app);
        thread::spawn(move || {
            job.phase("checking");
            if job.tick(600) && job.verify(2380, "Сверка контрольных сумм") {
                job.phase("idle");
            }
        });
    }

    pub fn cancel(&self, app: &AppHandle) {
        let was_running = self.phase() == "running";
        self.run.fetch_add(1, Ordering::SeqCst);
        self.paused.store(false, Ordering::SeqCst);
        if was_running {
            let _ = app.emit("game:completed", json!({ "minutes": 42 }));
        }
        *self.phase.lock().unwrap() = "idle";
        let _ = app.emit("game:phase", json!({ "phase": "idle" }));
    }

    pub fn pause(&self, paused: bool) {
        self.paused.store(paused, Ordering::SeqCst);
    }
}

#[derive(Default)]
pub struct Auth {
    pub pending: Mutex<Option<(String, u32)>>,
    pub recovery: AtomicBool,
}
