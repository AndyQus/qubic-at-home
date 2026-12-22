//! Prüft, ob der Computer mitrechnen kann. Ehrlich, bevor irgendetwas installiert wird.

use serde::Serialize;

#[derive(Serialize, Clone, Debug)]
pub struct Hardware {
    pub os: String,
    pub arch: String,
    pub cores: u32,
    pub ram_gb: f64,
    pub avx2: bool,
    pub avx512: bool,
    /// Kann der Miner hier laufen?
    pub supported: bool,
    /// Grund, falls nicht (Schlüssel für die Übersetzung in der Oberfläche)
    pub problem: Option<String>,
    /// Hinweis, falls es läuft, aber nicht optimal
    pub hint: Option<String>,
    /// Plattform-Schlüssel für das Miner-Verzeichnis, z. B. "windows-x64"
    pub platform: Option<String>,
    /// Gefundene Grafikkarten. Für die Anzeige und für `gpu_version` (welche Trainer-Art qli starten soll).
    pub gpus: Vec<Gpu>,
}

/// Eine Grafikkarte. `vendor`: "nvidia" (qli rechnet über CUDA), "amd" (je nach Epoche) oder "other" (rechnet nicht mit).
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Gpu {
    pub name: String,
    pub vendor: &'static str,
}

/// Hersteller aus dem Namen der Karte
pub fn gpu_vendor(name: &str) -> &'static str {
    let n = name.to_lowercase();
    if ["nvidia", "geforce", "quadro", "tesla"].iter().any(|k| n.contains(k)) {
        "nvidia"
    } else if ["amd", "radeon", "advanced micro devices"].iter().any(|k| n.contains(k)) {
        "amd"
    } else {
        "other"
    }
}

/// Trainer-Version für qli (`Trainer:GpuVersion`): "CUDA", sobald eine Nvidia-Karte da ist, sonst "AMD", sonst None.
/// Ohne Angabe soll qli die Karte selbst erkennen; das schlägt fehl (gemessen: RTX 4060 Ti mit aktuellem Treiber,
/// qli 3.14.1.0 meldet „GPU: Disabled“, mit `GpuVersion=CUDA` dagegen „Enabled with CUDA“).
pub fn gpu_version(gpus: &[Gpu]) -> Option<&'static str> {
    if gpus.iter().any(|g| g.vendor == "nvidia") {
        Some("CUDA")
    } else if gpus.iter().any(|g| g.vendor == "amd") {
        Some("AMD")
    } else {
        None
    }
}

fn to_gpus(names: impl IntoIterator<Item = String>) -> Vec<Gpu> {
    let mut v: Vec<Gpu> = Vec::new();
    for name in names.into_iter().map(|n| n.trim().to_string()).filter(|n| !n.is_empty()) {
        if !v.iter().any(|g| g.name == name) {
            v.push(Gpu { vendor: gpu_vendor(&name), name });
        }
    }
    v
}

/// Windows: Namen der Grafiktreiber aus der Registry (Geräteklasse „Grafikkarten“). Schnell und ohne PowerShell.
#[cfg(windows)]
fn gpu_names() -> Vec<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let out = std::process::Command::new("reg")
        .args(["query", r"HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}", "/s", "/v", "DriverDesc"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let Ok(out) = out else { return Vec::new() };
    parse_reg_driver_desc(&String::from_utf8_lossy(&out.stdout))
}

/// Zeilen der Form `    DriverDesc    REG_SZ    NVIDIA GeForce RTX 4060 Ti`
#[cfg_attr(not(windows), allow(dead_code))]
fn parse_reg_driver_desc(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.trim_start().starts_with("DriverDesc"))
        .filter_map(|l| l.split_once("REG_SZ").map(|(_, n)| n.trim().to_string()))
        .collect()
}

/// Linux: Anzeige-Geräte aus `lspci`; ohne lspci nur der Hersteller aus /sys.
#[cfg(not(windows))]
fn gpu_names() -> Vec<String> {
    if let Ok(out) = std::process::Command::new("lspci").output() {
        let names = parse_lspci(&String::from_utf8_lossy(&out.stdout));
        if !names.is_empty() {
            return names;
        }
    }
    let Ok(dir) = std::fs::read_dir("/sys/class/drm") else { return Vec::new() };
    dir.flatten()
        .filter_map(|e| std::fs::read_to_string(e.path().join("device/vendor")).ok())
        .filter_map(|v| match v.trim() {
            "0x10de" => Some("NVIDIA GPU".to_string()),
            "0x1002" => Some("AMD GPU".to_string()),
            _ => None,
        })
        .collect()
}

/// Zeilen wie `01:00.0 VGA compatible controller: NVIDIA Corporation AD106 [GeForce RTX 4060 Ti] (rev a1)`
#[cfg_attr(windows, allow(dead_code))]
fn parse_lspci(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| ["VGA compatible controller", "3D controller", "Display controller"].iter().any(|k| l.contains(k)))
        .filter_map(|l| l.split_once(": ").map(|(_, n)| n.trim().to_string()))
        .collect()
}

pub fn detect() -> Hardware {
    let mut sys = sysinfo::System::new();
    sys.refresh_memory();
    let ram_gb = sys.total_memory() as f64 / 1_073_741_824.0;
    let cores = std::thread::available_parallelism().map(|n| n.get() as u32).unwrap_or(1);

    #[cfg(target_arch = "x86_64")]
    let (avx2, avx512) = (std::is_x86_feature_detected!("avx2"), std::is_x86_feature_detected!("avx512f"));
    #[cfg(not(target_arch = "x86_64"))]
    let (avx2, avx512) = (false, false);

    let platform = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Some("windows-x64".to_string()),
        ("linux", "x86_64") => Some("linux-x64".to_string()),
        ("linux", "aarch64") => Some("linux-arm64".to_string()),
        _ => None,
    };

    let (supported, problem) = if platform.is_none() {
        (false, Some("hw.unsupported_os".to_string()))
    } else if cfg!(target_arch = "x86_64") && !avx2 {
        (false, Some("hw.no_avx2".to_string()))
    } else {
        (true, None)
    };
    let hint = (supported && ram_gb < 15.0).then(|| "hw.low_ram".to_string());

    Hardware {
        os: std::env::consts::OS.into(),
        arch: std::env::consts::ARCH.into(),
        cores,
        ram_gb: (ram_gb * 10.0).round() / 10.0,
        avx2,
        avx512,
        supported,
        problem,
        hint,
        platform,
        gpus: to_gpus(gpu_names()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpus_from_registry_and_lspci() {
        let reg = "\r\nHKEY_LOCAL_MACHINE\\...\\0000\r\n    DriverDesc    REG_SZ    Intel(R) Iris(R) Xe Graphics\r\n\r\n\
                   HKEY_LOCAL_MACHINE\\...\\0001\r\n    DriverDesc    REG_SZ    NVIDIA GeForce RTX 4060 Ti\r\n\r\nSuchvorgang abgeschlossen.\r\n";
        let g = to_gpus(parse_reg_driver_desc(reg));
        assert_eq!(g, vec![
            Gpu { name: "Intel(R) Iris(R) Xe Graphics".into(), vendor: "other" },
            Gpu { name: "NVIDIA GeForce RTX 4060 Ti".into(), vendor: "nvidia" },
        ]);
        let lspci = "00:02.0 VGA compatible controller: Intel Corporation UHD Graphics 770\n\
                     01:00.0 VGA compatible controller: Advanced Micro Devices, Inc. [AMD/ATI] Navi 32 [Radeon RX 7800 XT]\n\
                     02:00.0 3D controller: NVIDIA Corporation AD106 [GeForce RTX 4060 Ti] (rev a1)\n\
                     00:1f.3 Audio device: Intel Corporation Device";
        let v: Vec<_> = to_gpus(parse_lspci(lspci)).into_iter().map(|g| g.vendor).collect();
        assert_eq!(v, vec!["other", "amd", "nvidia"]);
    }

    #[test]
    fn gpu_version_for_qli() {
        let g = |name: &str| Gpu { name: name.into(), vendor: gpu_vendor(name) };
        assert_eq!(gpu_version(&[g("Intel UHD 770"), g("NVIDIA GeForce RTX 4060 Ti")]), Some("CUDA"));
        assert_eq!(gpu_version(&[g("AMD Radeon RX 7800 XT")]), Some("AMD"));
        assert_eq!(gpu_version(&[g("AMD Radeon RX 7800 XT"), g("NVIDIA GeForce RTX 3080")]), Some("CUDA"), "Nvidia hat Vorrang");
        assert_eq!(gpu_version(&[g("Intel UHD 770")]), None, "keine passende Karte: qli selbst entscheiden lassen");
        assert_eq!(gpu_version(&[]), None);
    }
}
