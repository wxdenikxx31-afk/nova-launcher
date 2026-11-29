use serde::Serialize;
use std::path::Path;
use sysinfo::{Disks, System};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    os: String,
    cpu: String,
    cores: usize,
    ram_total: u64,
    ram_free: u64,
    gpu: String,
    disk_free: u64,
    disk_total: u64,
    disk_mount: String,
    uptime: u64,
}

pub fn info(game_dir: &str) -> Result<SystemInfo, sysinfo::Error> {
    let mut sys = System::new()?;
    sys.refresh_memory();
    sys.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());

    let cpu = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Неизвестный процессор".into());

    let target = if game_dir.is_empty() { "C:\\" } else { game_dir }.to_lowercase();
    let disks = Disks::new_with_refreshed_list()?;
    let disk = disks
        .iter()
        .filter(|d| target.starts_with(&d.mount_point().to_string_lossy().to_lowercase()))
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .or_else(|| disks.iter().next());

    Ok(SystemInfo {
        os: System::long_os_version().unwrap_or_else(|_| "Windows".into()),
        cpu,
        cores: sys.cpus().len(),
        ram_total: sys.total_memory(),
        ram_free: sys.available_memory(),
        gpu: gpu_name().unwrap_or_else(|| "Не удалось определить".into()),
        disk_free: disk.map(|d| d.available_space()).unwrap_or(0),
        disk_total: disk.map(|d| d.total_space()).unwrap_or(0),
        disk_mount: disk
            .map(|d| d.mount_point().to_string_lossy().trim_end_matches('\\').to_string())
            .unwrap_or_else(|| "C:".into()),
        uptime: System::uptime().unwrap_or(0),
    })
}

pub fn is_gta_dir(dir: &str) -> bool {
    !dir.is_empty() && Path::new(dir).join("GTA5.exe").is_file()
}

pub fn is_ragemp_dir(dir: &str) -> bool {
    !dir.is_empty() && Path::new(dir).join("updater.exe").is_file()
}

#[cfg(windows)]
mod reg {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY};
    use winreg::RegKey;

    pub fn string(hive: winreg::HKEY, path: &str, name: &str) -> Option<String> {
        RegKey::predef(hive)
            .open_subkey_with_flags(path, KEY_READ | KEY_WOW64_32KEY)
            .or_else(|_| RegKey::predef(hive).open_subkey_with_flags(path, KEY_READ))
            .ok()?
            .get_value::<String, _>(name)
            .ok()
            .map(|s| s.trim().trim_end_matches('\\').to_string())
            .filter(|s| !s.is_empty())
    }

    pub const HKLM: winreg::HKEY = HKEY_LOCAL_MACHINE;
    pub const HKCU: winreg::HKEY = HKEY_CURRENT_USER;
}

#[cfg(windows)]
pub fn detect_gta() -> Option<String> {
    let candidates = [
        (reg::HKLM, r"SOFTWARE\Rockstar Games\Grand Theft Auto V", "InstallFolder"),
        (reg::HKLM, r"SOFTWARE\Rockstar Games\GTAV", "InstallFolderSteam"),
        (reg::HKLM, r"SOFTWARE\Rockstar Games\GTAV", "InstallFolderEpic"),
        (reg::HKLM, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Steam App 271590", "InstallLocation"),
    ];
    candidates
        .iter()
        .filter_map(|(hive, path, name)| reg::string(*hive, path, name))
        .map(|p| if p.to_lowercase().ends_with("\\gtav") { p[..p.len() - 5].to_string() } else { p })
        .find(|p| is_gta_dir(p))
}

#[cfg(windows)]
pub fn detect_ragemp() -> Option<String> {
    reg::string(reg::HKCU, r"Software\RAGE-MP", "rage_path").filter(|p| is_ragemp_dir(p))
}

#[cfg(windows)]
fn gpu_name() -> Option<String> {
    let class = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
    let names: Vec<String> = (0..6)
        .filter_map(|i| reg::string(reg::HKLM, &format!(r"{class}\{i:04}"), "DriverDesc"))
        .filter(|n| !n.contains("Basic") && !n.contains("Virtual") && !n.contains("Parsec"))
        .collect();
    names
        .iter()
        .find(|n| n.contains("NVIDIA") || n.contains("Radeon RX") || n.contains("Arc"))
        .or_else(|| names.first())
        .cloned()
}

#[cfg(not(windows))]
pub fn detect_gta() -> Option<String> {
    None
}

#[cfg(not(windows))]
pub fn detect_ragemp() -> Option<String> {
    None
}

#[cfg(not(windows))]
fn gpu_name() -> Option<String> {
    None
}
