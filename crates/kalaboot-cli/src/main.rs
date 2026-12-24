//! KalaBoot CLI — `list`, `verify`, `write`.
//!
//! Safety: `write` requires `--yes` **and** a safe target
//! ([`kalaboot_core::is_safe_target`]); system disks and non-removable
//! disks are always refused, even with `--yes`.

use clap::{Parser, Subcommand, ValueEnum};
use kalaboot_core::{
    analyse_iso, checksums_file, is_safe_target, list_disks, require_elevation_for_disk,
    sha256_file, verify_after_write, write_dd, write_iso_mode, Disk, IsoModeOptions, KalabootError,
    WriteMode,
};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

/// KalaBoot — bootable USB creator (GPLv3).
#[derive(Parser)]
#[command(name = "kalaboot-cli", version, about = "KalaBoot — bootable USB creator", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

/// Write mode: raw DD copy or ISO file-copy mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum ModeArg {
    /// Raw sector-by-sector copy of the whole image.
    Dd,
    /// Partition + format + copy the ISO's files (WUE-capable).
    Iso,
}

impl From<ModeArg> for WriteMode {
    fn from(m: ModeArg) -> WriteMode {
        match m {
            ModeArg::Dd => WriteMode::Dd,
            ModeArg::Iso => WriteMode::Iso,
        }
    }
}

#[derive(Subcommand)]
enum Commands {
    /// List physical disks (removable USB sticks are the safe targets).
    List,
    /// Analyse an ISO image: ISO 9660 / El Torito boot info + all four checksums.
    Verify {
        /// Path to the .iso image.
        iso: PathBuf,
    },
    /// Write an ISO image onto a disk (DESTROYS all data on it).
    Write {
        /// Path to the .iso image.
        #[arg(long)]
        iso: PathBuf,
        /// Disk index from `kalaboot list`.
        #[arg(long)]
        disk: u32,
        /// Required: confirm you know the target disk will be erased.
        #[arg(long)]
        yes: bool,
        /// Write mode: `dd` (raw copy) or `iso` (partition + format + copy files).
        #[arg(long, value_enum, default_value_t = ModeArg::Dd)]
        mode: ModeArg,
        /// Check the device for bad blocks (1 pass) before writing; aborts on any bad block.
        #[arg(long)]
        bad_blocks: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("kalaboot: error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), KalabootError> {
    match cli.command {
        Commands::List => cmd_list(),
        Commands::Verify { iso } => cmd_verify(&iso),
        Commands::Write {
            iso,
            disk,
            yes,
            mode,
            bad_blocks,
        } => cmd_write(&iso, disk, yes, mode, bad_blocks),
    }
}

fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{size:.1} {}", UNITS[unit])
    }
}

fn cmd_list() -> Result<(), KalabootError> {
    let disks = list_disks();
    if disks.is_empty() {
        println!("No physical disks found.");
        return Ok(());
    }
    println!(
        "{:<5} {:<16} {:>10}  {:<14} {:<10} {:<7} {:<6} LETTER",
        "IDX", "NAME", "SIZE", "SERIAL", "BUS", "REMOV.", "SYSTEM"
    );
    for d in &disks {
        let safe = if is_safe_target(d) { "SAFE" } else { "BLOCKED" };
        println!(
            "{:<5} {:<16} {:>10}  {:<14} {:<10} {:<7} {:<6} {}  [{safe}]",
            d.index,
            d.name,
            human_size(d.size_bytes),
            if d.serial.is_empty() { "-" } else { &d.serial },
            d.bus_type,
            if d.removable { "yes" } else { "no" },
            if d.is_system { "yes" } else { "no" },
            d.drive_letter
                .map(|c| c.to_string())
                .unwrap_or_else(|| "-".to_string()),
        );
    }
    println!("\nOnly disks marked SAFE can be written to. System disks are never listed as safe.");
    Ok(())
}

fn cmd_verify(iso: &Path) -> Result<(), KalabootError> {
    println!("Analysing {} ...", iso.display());
    let info = analyse_iso(iso)?;
    println!("ISO:        {}", info.path.display());
    println!(
        "Size:       {} ({} bytes)",
        human_size(info.size_bytes),
        info.size_bytes
    );
    println!("Windows:    {}", yes_no(info.is_windows));
    println!("UEFI boot:  {}", yes_no(info.is_uefi_bootable));
    println!("BIOS boot:  {}", yes_no(info.is_bios_bootable));
    if !info.is_uefi_bootable && !info.is_bios_bootable {
        println!("WARNING: no El Torito boot entry found — this ISO may not be bootable.");
    }
    // All four checksums in one streaming pass (FR-08).
    let sums = checksums_file(iso, &mut |_, _| {})?;
    println!("MD5:        {}", sums.md5);
    println!("SHA-1:      {}", sums.sha1);
    println!("SHA-256:    {}", sums.sha256);
    println!("SHA-512:    {}", sums.sha512);
    Ok(())
}

fn cmd_write(
    iso: &Path,
    disk_index: u32,
    yes: bool,
    mode: ModeArg,
    bad_blocks: bool,
) -> Result<(), KalabootError> {
    if !yes {
        return Err(KalabootError::NotSupported(
            "refusing to write without --yes: writing destroys ALL data on the target disk"
                .to_string(),
        ));
    }
    let disks = list_disks();
    let disk: &Disk = disks
        .iter()
        .find(|d| d.index == disk_index)
        .ok_or_else(|| {
            KalabootError::NotSupported(format!(
                "no disk with index {disk_index} (see `kalaboot list`)"
            ))
        })?;
    if disk.is_system {
        return Err(KalabootError::UnsafeTarget(format!(
            "disk {} ({}) is the SYSTEM disk — writing to it is blocked",
            disk.index, disk.name
        )));
    }
    if !is_safe_target(disk) {
        return Err(KalabootError::UnsafeTarget(format!(
            "disk {} ({}) is not a safe target (must be removable and not the system disk)",
            disk.index, disk.name
        )));
    }
    // FR-05 elevation pre-check: fail fast with a clear message
    // instead of an access-denied error halfway through the write.
    require_elevation_for_disk(disk)?;

    let mode: WriteMode = mode.into();
    match mode {
        WriteMode::Dd => cmd_write_dd(iso, disk),
        WriteMode::Iso => cmd_write_iso(iso, disk, bad_blocks),
    }
}

fn cmd_write_dd(iso: &Path, disk: &Disk) -> Result<(), KalabootError> {
    println!("Verifying ISO SHA-256 before writing ...");
    let expected = sha256_file(iso, &mut |done, total| {
        print!(
            "\rHashing: {:.1}% ({}/{})",
            pct(done, total),
            human_size(done),
            human_size(total)
        );
        let _ = std::io::stdout().flush();
    })?;
    println!("\nSHA-256: {expected}");
    println!(
        "Writing {} ({} bytes) to disk {} ({}, {}) — ALL DATA ON THE TARGET WILL BE DESTROYED.",
        iso.display(),
        human_size(std::fs::metadata(iso).map(|m| m.len()).unwrap_or(0)),
        disk.index,
        disk.name,
        human_size(disk.size_bytes),
    );
    let cancel = AtomicBool::new(false);
    write_dd(
        iso,
        disk,
        &mut |p| {
            print!(
                "\r{:5.1}%  {:6.1} MB/s  ETA {:>4}  {}",
                p.percent,
                p.bytes_per_sec / (1024.0 * 1024.0),
                p.eta_secs
                    .map(|s| format!("{s:>4}s"))
                    .unwrap_or_else(|| "  -- ".to_string()),
                p.current_file
            );
            let _ = std::io::stdout().flush();
        },
        &cancel,
    )?;
    println!("\nWrite complete. Verifying ...");
    if verify_after_write(iso, disk)? {
        println!("READY — verify passed, SHA-256 matches.");
        Ok(())
    } else {
        Err(KalabootError::HashMismatch {
            expected,
            actual: "target hash differs from source".to_string(),
        })
    }
}

fn cmd_write_iso(iso: &Path, disk: &Disk, bad_blocks: bool) -> Result<(), KalabootError> {
    let label = iso
        .file_stem()
        .map(|s| {
            let mut lbl: String = s
                .to_string_lossy()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            lbl = lbl.to_uppercase();
            lbl.truncate(11);
            lbl
        })
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| "KALABOOT".to_string());
    println!(
        "Writing {} in ISO mode (partition + format + copy files) to disk {} ({}, {}) — ALL DATA ON THE TARGET WILL BE DESTROYED.",
        iso.display(),
        disk.index,
        disk.name,
        human_size(disk.size_bytes),
    );
    let cancel = AtomicBool::new(false);
    let options = IsoModeOptions {
        volume_label: label,
        check_bad_blocks: bad_blocks,
        bad_block_passes: 1,
        ..Default::default()
    };
    write_iso_mode(
        iso,
        disk,
        &options,
        &mut |p| {
            print!(
                "\r{:5.1}%  {:6.1} MB/s  ETA {:>4}  {}",
                p.percent,
                p.bytes_per_sec / (1024.0 * 1024.0),
                p.eta_secs
                    .map(|s| format!("{s:>4}s"))
                    .unwrap_or_else(|| "  -- ".to_string()),
                p.current_file
            );
            let _ = std::io::stdout().flush();
        },
        &cancel,
    )?;
    // No raw-image verify in ISO mode: the target holds files, not a
    // byte copy of the ISO, so SHA-256 of the disk cannot match.
    println!("\nREADY — ISO files copied.");
    Ok(())
}

fn pct(done: u64, total: u64) -> f64 {
    if total == 0 {
        100.0
    } else {
        done as f64 / total as f64 * 100.0
    }
}

fn yes_no(v: bool) -> &'static str {
    if v {
        "yes"
    } else {
        "no"
    }
}
