//! Suspend aman keur Linux: proses WebKit dibekukeun ngan sanggeus
//! jendela nyumput cukup lila jeung aktivitas CPU-na geus sepi.

#[cfg(target_os = "linux")]
mod linux {
    use std::{
        collections::HashSet,
        fs,
        process::Command,
        sync::atomic::{AtomicBool, AtomicUsize, Ordering},
        thread,
        time::Duration,
    };

    static GENERATION: AtomicUsize = AtomicUsize::new(0);
    static SUSPENDED: AtomicBool = AtomicBool::new(false);

    fn descendant_pids() -> Vec<u32> {
        let root = std::process::id();
        let mut parents: Vec<(u32, u32, String)> = Vec::new();
        let Ok(entries) = fs::read_dir("/proc") else {
            return Vec::new();
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(pid) = name.to_str().and_then(|s| s.parse::<u32>().ok()) else {
                continue;
            };
            let Ok(stat) = fs::read_to_string(format!("/proc/{pid}/stat")) else {
                continue;
            };
            let Some(close) = stat.rfind(')') else {
                continue;
            };
            let fields: Vec<&str> = stat[close + 2..].split_whitespace().collect();
            let Some(ppid) = fields.get(1).and_then(|s| s.parse::<u32>().ok()) else {
                continue;
            };
            let cmd = fs::read(format!("/proc/{pid}/cmdline"))
                .map(|bytes| String::from_utf8_lossy(&bytes).replace('\0', " "))
                .unwrap_or_default();
            parents.push((pid, ppid, cmd));
        }
        let mut wanted: HashSet<u32> = HashSet::from([root]);
        let mut result = Vec::new();
        loop {
            let mut grew = false;
            for (pid, ppid, cmd) in &parents {
                if wanted.contains(ppid) && !wanted.contains(pid) {
                    wanted.insert(*pid);
                    grew = true;
                    if cmd.contains("WebKitWebProcess") || cmd.contains("WebKitNetworkProcess") {
                        result.push(*pid);
                    }
                }
            }
            if !grew {
                break;
            }
        }
        result
    }

    fn cpu_ticks(pid: u32) -> Option<u64> {
        let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        let close = stat.rfind(')')?;
        let fields: Vec<&str> = stat[close + 2..].split_whitespace().collect();
        let utime: u64 = fields.get(11)?.parse().ok()?;
        let stime: u64 = fields.get(12)?.parse().ok()?;
        Some(utime + stime)
    }

    fn signal(pids: &[u32], signal: &str) {
        for pid in pids {
            let _ = Command::new("kill")
                .arg(signal)
                .arg(pid.to_string())
                .status();
        }
    }

    fn is_quiet(pids: &[u32]) -> bool {
        let before: u64 = pids.iter().filter_map(|pid| cpu_ticks(*pid)).sum();
        thread::sleep(Duration::from_secs(5));
        let after: u64 = pids.iter().filter_map(|pid| cpu_ticks(*pid)).sum();
        // 100 ticks kira-kira 1 detik CPU dina Linux umum.
        // Di handap 50 ticks salila 5 detik hartina di handap 10% hiji core.
        after.saturating_sub(before) < 50
    }

    pub fn schedule() {
        let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
        thread::spawn(move || {
            thread::sleep(Duration::from_secs(120));
            loop {
                if GENERATION.load(Ordering::SeqCst) != generation {
                    return;
                }
                let pids = descendant_pids();
                if pids.is_empty() {
                    return;
                }
                if is_quiet(&pids) {
                    if GENERATION.load(Ordering::SeqCst) != generation {
                        return;
                    }
                    signal(&pids, "-STOP");
                    SUSPENDED.store(true, Ordering::SeqCst);
                    eprintln!("[emus:suspend] WebKit disuspend sanggeus sepi");
                    return;
                }
                eprintln!("[emus:suspend] masih aya aktivitas, suspend ditunda");
                thread::sleep(Duration::from_secs(60));
            }
        });
    }

    pub fn resume() {
        GENERATION.fetch_add(1, Ordering::SeqCst);
        if SUSPENDED.swap(false, Ordering::SeqCst) {
            let pids = descendant_pids();
            signal(&pids, "-CONT");
            eprintln!("[emus:suspend] WebKit dihurungkeun deui");
        }
    }
}

#[cfg(target_os = "linux")]
pub use linux::{resume, schedule};

#[cfg(not(target_os = "linux"))]
pub fn schedule() {}

#[cfg(not(target_os = "linux"))]
pub fn resume() {}
