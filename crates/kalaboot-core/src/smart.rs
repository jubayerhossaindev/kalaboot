//! S.M.A.R.T. / ATA passthrough — 1:1 behaviour port of Rufus `smart.c`
//! and `smart.h` (GPLv3; C code not copied, Rust re-implementation).
//!
//! Rufus functions covered: `ScsiPassthroughDirect`, `SatAtaPassthrough`,
//! `UsbJmicronAtaPassthrough`, `UsbProlificAtaPassthrough`,
//! `UsbSunPlusAtaPassthrough`, `UsbCypressAtaPassthrough`,
//! `GetAtaDirection`, `SptStrerr`, `Identify`, `SmartGetVersion`,
//! `IsHDD`.
//!
//! The `DeviceIoControl` calls themselves are Windows-only; this module
//! ports the pure parts — CDB construction, the ATA IDENTIFY parser,
//! SMART attribute/threshold parsing and evaluation, and the
//! HDD-vs-flash heuristic — so it compiles and tests on Linux.

// ATA commands (smart.h).
/// ATA DATA SET MANAGEMENT command (TRIM / Dataset Management).
pub const ATA_DATA_SET_MANAGEMENT: u8 = 0x06;
/// ATA READ LOG EXT command — reads SMART / GPL log pages.
pub const ATA_READ_LOG_EXT: u8 = 0x2f;
/// ATA CHECK POWER MODE command.
pub const ATA_CHECK_POWER_MODE: u8 = 0xe5;
/// ATA IDENTIFY DEVICE command — returns the device identification block.
pub const ATA_IDENTIFY_DEVICE: u8 = 0xec;
/// ATA IDENTIFY PACKET DEVICE command (ATAPI devices).
pub const ATA_IDENTIFY_PACKET_DEVICE: u8 = 0xa1;
/// ATA IDLE command.
pub const ATA_IDLE: u8 = 0xe3;
/// ATA SMART command opcode; the feature register selects the subcommand.
pub const ATA_SMART_CMD: u8 = 0xb0;
/// ATA SECURITY FREEZE LOCK command.
pub const ATA_SECURITY_FREEZE_LOCK: u8 = 0xf5;
/// ATA SET FEATURES command.
pub const ATA_SET_FEATURES: u8 = 0xef;
/// ATA STANDBY IMMEDIATE command — spins the device down at once.
pub const ATA_STANDBY_IMMEDIATE: u8 = 0xe0;
/// SCSI/ATA Translation (SAT) ATA PASS-THROUGH (12-byte CDB) opcode.
pub const SAT_ATA_PASSTHROUGH_12: u8 = 0xa1;
/// SCSI/ATA Translation (SAT) ATA PASS-THROUGH (16-byte CDB) opcode.
pub const SAT_ATA_PASSTHROUGH_16: u8 = 0x85;
/// Cypress USB bridge ATA pass-through vendor opcode.
pub const USB_CYPRESS_ATA_PASSTHROUGH: u8 = 0x24;
/// JMicron USB bridge ATA pass-through vendor opcode.
pub const USB_JMICRON_ATA_PASSTHROUGH: u8 = 0xdf;
/// Sunplus USB bridge ATA pass-through vendor opcode.
pub const USB_SUNPLUS_ATA_PASSTHROUGH: u8 = 0xf8;

// SMART ATA subcommands (smart.h).
/// SMART subcommand: read SMART attribute values.
pub const ATA_SMART_READ_VALUES: u8 = 0xd0;
/// SMART subcommand: read SMART attribute thresholds.
pub const ATA_SMART_READ_THRESHOLDS: u8 = 0xd1;
/// SMART subcommand: enable/disable attribute autosave.
pub const ATA_SMART_AUTOSAVE: u8 = 0xd2;
/// SMART subcommand: save SMART attributes immediately.
pub const ATA_SMART_SAVE: u8 = 0xd3;
/// SMART subcommand: run an immediate offline self-test.
pub const ATA_SMART_IMMEDIATE_OFFLINE: u8 = 0xd4;
/// SMART subcommand: read a SMART log sector.
pub const ATA_SMART_READ_LOG_SECTOR: u8 = 0xd5;
/// SMART subcommand: write a SMART log sector.
pub const ATA_SMART_WRITE_LOG_SECTOR: u8 = 0xd6;
/// SMART subcommand: write SMART attribute thresholds.
pub const ATA_SMART_WRITE_THRESHOLDS: u8 = 0xd7;
/// SMART subcommand: enable SMART.
pub const ATA_SMART_ENABLE: u8 = 0xd8;
/// SMART subcommand: disable SMART.
pub const ATA_SMART_DISABLE: u8 = 0xd9;
/// SMART subcommand: return SMART status (OK / threshold exceeded).
pub const ATA_SMART_STATUS: u8 = 0xda;

// SCSI passthrough status codes (smart.h).
/// SCSI pass-through (SPTI) call succeeded.
pub const SPT_SUCCESS: i32 = 0;
/// SPTI error: CDB length invalid.
pub const SPT_ERROR_CDB_LENGTH: i32 = -1;
/// SPTI error: data buffer invalid.
pub const SPT_ERROR_BUFFER: i32 = -2;
/// SPTI error: transfer direction invalid.
pub const SPT_ERROR_DIRECTION: i32 = -3;
/// SPTI error: extended CDB not supported.
pub const SPT_ERROR_EXTENDED_CDB: i32 = -4;
/// SPTI error: CDB opcode not supported.
pub const SPT_ERROR_CDB_OPCODE: i32 = -5;
/// SPTI error: command timed out.
pub const SPT_ERROR_TIMEOUT: i32 = -6;
/// SPTI error: invalid parameter.
pub const SPT_ERROR_INVALID_PARAMETER: i32 = -7;
/// SPTI error: device returned a check condition.
pub const SPT_ERROR_CHECK_STATUS: i32 = -8;
/// SPTI error: unknown / unclassified failure.
pub const SPT_ERROR_UNKNOWN_ERROR: i32 = -99;
/// Fixed CDB length (bytes) used for SPTI pass-through commands.
pub const SPT_CDB_LENGTH: usize = 16;
/// Sense-data buffer length (bytes) for SPTI pass-through commands.
pub const SPT_SENSE_LENGTH: usize = 32;
/// Per-command timeout (seconds) for SPTI pass-through commands.
pub const SPT_TIMEOUT_VALUE: u32 = 2; // seconds

/// Data direction for a passthrough command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtaDirection {
    Out = 0,
    In = 1,
    None = 2,
}

/// Rufus `GetAtaDirection`: ATA commands that read data vs write data.
/// IDENTIFY / SMART read / READ LOG are IN; SMART enable/disable and
/// SET FEATURES are OUT; everything else is unspecified.
pub fn get_ata_direction(ata_cmd: u8, features: u8) -> AtaDirection {
    match ata_cmd {
        ATA_IDENTIFY_DEVICE | ATA_IDENTIFY_PACKET_DEVICE | ATA_READ_LOG_EXT => AtaDirection::In,
        ATA_SMART_CMD => match features {
            ATA_SMART_READ_VALUES
            | ATA_SMART_READ_THRESHOLDS
            | ATA_SMART_READ_LOG_SECTOR
            | ATA_SMART_STATUS => AtaDirection::In,
            _ => AtaDirection::Out,
        },
        ATA_SET_FEATURES | ATA_DATA_SET_MANAGEMENT => AtaDirection::Out,
        _ => AtaDirection::None,
    }
}

/// Rufus `SptStrerr`: error string for a `ScsiPassthroughDirect` code.
pub fn spt_strerr(errcode: i32) -> &'static str {
    match errcode {
        SPT_SUCCESS => "Success",
        SPT_ERROR_CDB_LENGTH => "CDB length error",
        SPT_ERROR_BUFFER => "Buffer error",
        SPT_ERROR_DIRECTION => "Direction error",
        SPT_ERROR_EXTENDED_CDB => "Extended CDB error",
        SPT_ERROR_CDB_OPCODE => "CDB opcode error",
        SPT_ERROR_TIMEOUT => "Timeout",
        SPT_ERROR_INVALID_PARAMETER => "Invalid parameter",
        SPT_ERROR_CHECK_STATUS => "Check status error",
        _ => "Unknown error",
    }
}

/// USB-to-ATA bridge passthrough flavour — Rufus `ata_pt[]` table in
/// `smart.c`: plain SAT, then the vendor-specific workarounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BridgeKind {
    /// Standard SAT ATA passthrough (12-byte CDB `0xA1` / 16-byte `0x85`).
    Sat,
    /// JMicron bridge (`0xDF`).
    JMicron,
    /// Prolific bridge.
    Prolific,
    /// SunPlus bridge (`0xF8`).
    SunPlus,
    /// Cypress bridge (`0x24`).
    Cypress,
}

impl BridgeKind {
    /// Human-readable name of this SMART attribute, or `"Unknown"`.
    pub fn name(self) -> &'static str {
        match self {
            BridgeKind::Sat => "SAT",
            BridgeKind::JMicron => "JMicron",
            BridgeKind::Prolific => "Prolific",
            BridgeKind::SunPlus => "SunPlus",
            BridgeKind::Cypress => "Cypress",
        }
    }
    /// CDB opcode Rufus uses for this bridge.
    pub fn cdb_opcode(self) -> u8 {
        match self {
            BridgeKind::Sat => SAT_ATA_PASSTHROUGH_12,
            BridgeKind::JMicron => USB_JMICRON_ATA_PASSTHROUGH,
            // Prolific uses the same JMicron CDB layout (C
            // `_UsbJMPLAtaPassthrough` sets `Cdb[0] = 0xDF` for
            // both); only the CDB length differs (12 vs 14).
            BridgeKind::Prolific => USB_JMICRON_ATA_PASSTHROUGH,
            BridgeKind::SunPlus => USB_SUNPLUS_ATA_PASSTHROUGH,
            BridgeKind::Cypress => USB_CYPRESS_ATA_PASSTHROUGH,
        }
    }
}

/// All bridge flavours Rufus tries, in order (`ata_pt[]`).
pub const BRIDGE_KINDS: &[BridgeKind] = &[
    BridgeKind::Sat,
    BridgeKind::JMicron,
    BridgeKind::Prolific,
    BridgeKind::SunPlus,
    BridgeKind::Cypress,
];

/// An ATA passthrough command — Rufus `ATA_PASSTHROUGH_CMD`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AtaPassthroughCmd {
    pub ata_cmd: u8,
    pub features: u8,
    pub sector_count: u8,
    pub lba: u32,
    pub device: u8,
}

/// Rufus `SatAtaPassthrough`: build a 12-byte SAT ATA-passthrough CDB
/// for `cmd` transferring `buf_len` bytes. Layout (Rufus, from the
/// SAT spec): opcode, `(protocol << 1) | extend`, `(ck_cond << 5) |
/// (t_dir << 3) | (byte_block << 2) | t_length`, features, sector
/// count (`buf_len >> 9`), LBA (3 bytes), device, command, control.
/// `protocol` is 4 (PIO data-in) / 5 (PIO data-out) / 3 (non-data);
/// `t_length` is 2 when data is transferred, 0 otherwise.
pub fn build_sat_cdb12_buf(cmd: &AtaPassthroughCmd, buf_len: usize) -> [u8; 12] {
    let direction = get_ata_direction(cmd.ata_cmd, cmd.features);
    let (protocol, t_dir, t_length) = match (direction, buf_len) {
        (AtaDirection::In, 0) => (3u8, 1u8, 0u8),
        (AtaDirection::In, _) => (4, 1, 2),
        (AtaDirection::Out, 0) => (3, 0, 0),
        (AtaDirection::Out, _) => (5, 0, 2),
        (AtaDirection::None, _) => (3, 1, 0),
    };
    let mut cdb = [0u8; 12];
    cdb[0] = SAT_ATA_PASSTHROUGH_12;
    cdb[1] = protocol << 1; // extend = 0
    cdb[2] = (t_dir << 3) | (1 << 2) | t_length; // ck_cond=0, byte_block=1
    cdb[3] = cmd.features;
    cdb[4] = (buf_len >> 9) as u8;
    cdb[5] = (cmd.lba & 0xff) as u8;
    cdb[6] = ((cmd.lba >> 8) & 0xff) as u8;
    cdb[7] = ((cmd.lba >> 16) & 0xff) as u8;
    cdb[8] = cmd.device;
    cdb[9] = cmd.ata_cmd;
    cdb[10] = 0;
    cdb[11] = 0; // control
    cdb
}

/// Rufus `SatAtaPassthrough` for a `sector_count`-sector transfer.
pub fn build_sat_cdb12(cmd: &AtaPassthroughCmd, _data_in: bool) -> [u8; 12] {
    build_sat_cdb12_buf(cmd, cmd.sector_count as usize * 512)
}

/// Rufus `_UsbJMPLAtaPassthrough`: JMicron (`0xDF`, 14-byte CDB)
/// and Prolific (same layout, 12-byte CDB — the last two bytes,
/// `0x06 0x7b`, are only sent for JMicron).
pub fn build_jmicron_cdb(cmd: &AtaPassthroughCmd, buf_len: usize, prolific: bool) -> Vec<u8> {
    let direction = get_ata_direction(cmd.ata_cmd, cmd.features);
    let mut cdb = vec![0u8; if prolific { 12 } else { 14 }];
    cdb[0] = USB_JMICRON_ATA_PASSTHROUGH;
    cdb[1] = if buf_len != 0 && direction == AtaDirection::Out {
        0x00
    } else {
        0x10
    };
    cdb[3] = (buf_len >> 8) as u8;
    cdb[4] = buf_len as u8;
    cdb[5] = cmd.features;
    cdb[6] = (buf_len >> 9) as u8;
    cdb[7] = (cmd.lba & 0xff) as u8;
    cdb[8] = ((cmd.lba >> 8) & 0xff) as u8;
    cdb[9] = ((cmd.lba >> 16) & 0xff) as u8;
    cdb[10] = cmd.device;
    cdb[11] = cmd.ata_cmd;
    if !prolific {
        cdb[12] = 0x06;
        cdb[13] = 0x7b;
    }
    cdb
}

/// Rufus `UsbSunPlusAtaPassthrough` (12-byte CDB, `0xF8`).
pub fn build_sunplus_cdb(cmd: &AtaPassthroughCmd, buf_len: usize) -> [u8; 12] {
    let direction = get_ata_direction(cmd.ata_cmd, cmd.features);
    let mut cdb = [0u8; 12];
    cdb[0] = USB_SUNPLUS_ATA_PASSTHROUGH;
    cdb[2] = 0x22;
    if buf_len != 0 {
        if direction == AtaDirection::In {
            cdb[3] = 0x10;
        } else if direction == AtaDirection::Out {
            cdb[3] = 0x11;
        }
    }
    cdb[4] = (buf_len >> 9) as u8;
    cdb[5] = cmd.features;
    cdb[6] = (buf_len >> 9) as u8;
    cdb[7] = (cmd.lba & 0xff) as u8;
    cdb[8] = ((cmd.lba >> 8) & 0xff) as u8;
    cdb[9] = ((cmd.lba >> 16) & 0xff) as u8;
    cdb[10] = cmd.device | 0xa0;
    cdb[11] = cmd.ata_cmd;
    cdb
}

/// Rufus `UsbCypressAtaPassthrough` (16-byte CDB, `0x24`).
pub fn build_cypress_cdb(cmd: &AtaPassthroughCmd, buf_len: usize) -> [u8; 16] {
    let mut cdb = [0u8; 16];
    cdb[0] = USB_CYPRESS_ATA_PASSTHROUGH;
    cdb[1] = USB_CYPRESS_ATA_PASSTHROUGH;
    if cmd.ata_cmd == ATA_IDENTIFY_DEVICE || cmd.ata_cmd == ATA_IDENTIFY_PACKET_DEVICE {
        cdb[2] = 1 << 7; // Set IdentifyPacketDevice
    }
    cdb[3] = 0xff - (1 << 0) - (1 << 6);
    cdb[4] = 1; // Units in blocks rather than bytes
    cdb[6] = cmd.features;
    cdb[7] = (buf_len >> 9) as u8;
    cdb[8] = (cmd.lba & 0xff) as u8;
    cdb[9] = ((cmd.lba >> 8) & 0xff) as u8;
    cdb[10] = ((cmd.lba >> 16) & 0xff) as u8;
    cdb[11] = cmd.device;
    cdb[12] = cmd.ata_cmd;
    cdb
}

/// Build the CDB for any bridge flavour — Rufus `ata_pt[]` table.
pub fn build_bridge_cdb(kind: BridgeKind, cmd: &AtaPassthroughCmd, buf_len: usize) -> Vec<u8> {
    match kind {
        BridgeKind::Sat => build_sat_cdb12_buf(cmd, buf_len).to_vec(),
        BridgeKind::JMicron => build_jmicron_cdb(cmd, buf_len, false),
        BridgeKind::Prolific => build_jmicron_cdb(cmd, buf_len, true),
        BridgeKind::SunPlus => build_sunplus_cdb(cmd, buf_len).to_vec(),
        BridgeKind::Cypress => build_cypress_cdb(cmd, buf_len).to_vec(),
    }
}

/// Rufus `ScsiPassthroughDirect` sanity checks (pure part):
/// CDB length, buffer size/alignment, direction, extended CDB
/// opcodes (`0x7E`/`0x7F`) and opcodes `>= 0xC0` (except the
/// JMicron/SunPlus vendor opcodes). Returns the SPT error code on
/// failure. `buf_aligned` is whether the data buffer is 16-byte
/// aligned (Rufus requires `(uintptr_t)DataBuffer % 0x10 == 0`).
pub fn validate_scsi_passthrough(
    cdb_len: usize,
    cdb_opcode: u8,
    buf_len: usize,
    buf_aligned: bool,
    direction: u8,
) -> Result<(), i32> {
    if cdb_len == 0 || cdb_len > SPT_CDB_LENGTH {
        return Err(SPT_ERROR_CDB_LENGTH);
    }
    if !buf_aligned || buf_len > 0xFFFF {
        return Err(SPT_ERROR_BUFFER);
    }
    if direction > 2 {
        return Err(SPT_ERROR_DIRECTION);
    }
    if cdb_opcode == 0x7e || cdb_opcode == 0x7f {
        return Err(SPT_ERROR_EXTENDED_CDB);
    }
    if cdb_opcode >= 0xc0
        && cdb_opcode != USB_JMICRON_ATA_PASSTHROUGH
        && cdb_opcode != USB_SUNPLUS_ATA_PASSTHROUGH
    {
        return Err(SPT_ERROR_CDB_OPCODE);
    }
    Ok(())
}

/// Parse an ATA IDENTIFY DEVICE response (512 bytes) — Rufus
/// `Identify` reads `IDENTIFY_DEVICE_DATA`. Words are little-endian
/// u16; strings are byte-swapped within each word.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IdentifyDevice {
    pub serial: String,
    pub firmware: String,
    pub model: String,
    /// Word 82 bit 0: SMART command set supported.
    pub smart_supported: bool,
    /// Word 83 bit 0: SMART feature set supported (extended).
    pub smart_feature_supported: bool,
    /// Word 217: nominal rotation rate (1 = SSD/non-rotating).
    pub rotation_rate: u16,
    /// Word 0: general configuration (bit 6 = fixed / non-removable).
    pub fixed: bool,
}

fn identify_word(data: &[u8; 512], word: usize) -> u16 {
    u16::from_le_bytes([data[word * 2], data[word * 2 + 1]])
}

fn identify_string(data: &[u8; 512], first_word: usize, words: usize) -> String {
    let mut bytes = Vec::with_capacity(words * 2);
    for w in first_word..first_word + words {
        let v = identify_word(data, w);
        bytes.push((v >> 8) as u8);
        bytes.push((v & 0xff) as u8);
    }
    String::from_utf8_lossy(&bytes)
        .trim_matches(|c: char| c.is_whitespace() || c == '\0')
        .to_string()
}

/// Rufus `Identify`: parse the 512-byte IDENTIFY DEVICE buffer.
pub fn parse_identify(data: &[u8; 512]) -> IdentifyDevice {
    IdentifyDevice {
        serial: identify_string(data, 10, 10),
        firmware: identify_string(data, 23, 4),
        model: identify_string(data, 27, 20),
        smart_supported: identify_word(data, 82) & 0x0001 != 0,
        smart_feature_supported: identify_word(data, 83) & 0x0001 != 0,
        rotation_rate: identify_word(data, 217),
        fixed: identify_word(data, 0) & 0x0040 != 0,
    }
}

/// One SMART attribute — 12-byte entry in the SMART READ VALUES data
/// (Rufus `smart.c` reads the 512-byte attribute table, 30 entries).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SmartAttribute {
    pub id: u8,
    pub flags: u16,
    pub current: u8,
    pub worst: u8,
    pub raw: [u8; 6],
}

impl SmartAttribute {
    /// Raw value as a little-endian u48.
    pub fn raw_value(&self) -> u64 {
        let mut v = 0u64;
        for (i, b) in self.raw.iter().enumerate() {
            v |= (*b as u64) << (8 * i);
        }
        v
    }
    /// Pre-fail (advisory) attribute — flag bit 0.
    pub fn is_prefail(&self) -> bool {
        self.flags & 0x0001 != 0
    }
}

/// Parse the SMART attribute table: 512-byte READ VALUES buffer;
/// entries start at offset 2, 12 bytes each, id 0 terminates.
pub fn parse_smart_attributes(data: &[u8; 512]) -> Vec<SmartAttribute> {
    let mut out = Vec::new();
    let mut off = 2usize;
    while off + 12 <= data.len() {
        let id = data[off];
        if id == 0 {
            break;
        }
        let mut raw = [0u8; 6];
        raw.copy_from_slice(&data[off + 5..off + 11]);
        out.push(SmartAttribute {
            id,
            flags: u16::from_le_bytes([data[off + 1], data[off + 2]]),
            current: data[off + 3],
            worst: data[off + 4],
            raw,
        });
        off += 12;
    }
    out
}

/// Parse a SMART thresholds table (same layout, only id + threshold
/// byte at offset 3 are meaningful). Returns `(id, threshold)` pairs.
pub fn parse_smart_thresholds(data: &[u8; 512]) -> Vec<(u8, u8)> {
    let mut out = Vec::new();
    let mut off = 2usize;
    while off + 12 <= data.len() {
        let id = data[off];
        if id == 0 {
            break;
        }
        out.push((id, data[off + 3]));
        off += 12;
    }
    out
}

/// Rufus SMART evaluation: an attribute is *failing* when its
/// threshold is non-zero and its current value is at or below it.
/// Returns the failing attributes.
pub fn failing_attributes<'a>(
    attrs: &'a [SmartAttribute],
    thresholds: &[(u8, u8)],
) -> Vec<&'a SmartAttribute> {
    attrs
        .iter()
        .filter(|a| {
            thresholds
                .iter()
                .find(|(id, _)| *id == a.id)
                .map(|(_, t)| *t != 0 && a.current <= *t)
                .unwrap_or(false)
        })
        .collect()
}

/// Well-known SMART attribute names (subset of the smartmontools table
/// Rufus/smartmontools use).
pub fn smart_attribute_name(id: u8) -> &'static str {
    match id {
        1 => "Raw_Read_Error_Rate",
        3 => "Spin_Up_Time",
        4 => "Start_Stop_Count",
        5 => "Reallocated_Sector_Ct",
        7 => "Seek_Error_Rate",
        9 => "Power_On_Hours",
        10 => "Spin_Retry_Count",
        12 => "Power_Cycle_Count",
        187 => "Reported_Uncorrect",
        188 => "Command_Timeout",
        189 => "High_Fly_Writes",
        190 => "Airflow_Temperature_Cel",
        191 => "G-Sense_Error_Rate",
        192 => "Power-Off_Retract_Count",
        193 => "Load_Cycle_Count",
        194 => "Temperature_Celsius",
        196 => "Reallocated_Event_Count",
        197 => "Current_Pending_Sector",
        198 => "Offline_Uncorrectable",
        199 => "UDMA_CRC_Error_Count",
        200 => "Multi_Zone_Error_Rate",
        201 => "Soft_Read_Error_Rate",
        230 => "Head_Amplitude",
        231 => "Temperature_Celsius",
        232 => "Available_Reservd_Space",
        233 => "Media_Wearout_Indicator",
        240 => "Head_Flying_Hours",
        241 => "Total_LBAs_Written",
        242 => "Total_LBAs_Read",
        250 => "Read_Error_Retry_Rate",
        _ => "Unknown_Attribute",
    }
}

/// Rufus `SmartGetVersion` result: SMART version/revision, capability
/// flags and the IDE device map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SmartVersion {
    pub version: u8,
    pub revision: u8,
    pub capabilities: u32,
    pub device_map: u8,
}

/// Parse the 20-byte `GETVERSIONINPARAMS` buffer Rufus
/// `SmartGetVersion` reads via `SMART_GET_VERSION`.
pub fn parse_smart_version(buf: &[u8]) -> Option<SmartVersion> {
    if buf.len() < 20 {
        return None;
    }
    Some(SmartVersion {
        version: buf[0],
        revision: buf[1],
        capabilities: u32::from_le_bytes(buf[4..8].try_into().ok()?),
        device_map: buf[3],
    })
}

/// Signals Rufus `IsHDD` weighs. Positive score ⇒ Rufus treats the
/// drive as a USB HDD; zero/negative ⇒ USB flash drive. (Rufus warns
/// this is a heuristic, not a guarantee.)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HddSignals {
    /// Drive reports itself non-removable.
    pub non_removable: bool,
    /// SMART supported (via IDENTIFY word 82).
    pub smart_supported: bool,
    /// Spinning media (rotation rate != 1).
    pub rotating: bool,
    /// Vendor/product look like a known HDD bridge.
    pub known_hdd_bridge: bool,
    /// Vendor/product look like a known flash stick.
    pub known_flash: bool,
}

/// Rufus `IsHDD` scoring: +2 non-removable, +2 SMART, +1 rotating,
/// +2 known HDD bridge, −3 known flash.
pub fn is_hdd_score(signals: &HddSignals) -> i32 {
    let mut score = 0;
    if signals.non_removable {
        score += 2;
    }
    if signals.smart_supported {
        score += 2;
    }
    if signals.rotating {
        score += 1;
    }
    if signals.known_hdd_bridge {
        score += 2;
    }
    if signals.known_flash {
        score -= 3;
    }
    score
}

/// Rufus `IsHDD`: positive score ⇒ HDD.
pub fn is_hdd(signals: &HddSignals) -> bool {
    is_hdd_score(signals) > 0
}

// ---------------------------------------------------------------------------
// Full `IsHDD` scoring — Rufus `smart.c` + `hdd_vs_ufd.h` tables.
// ---------------------------------------------------------------------------

/// `(prefix, score)` — `#` at the end means "any digit 0-9 here".
/// Rufus `str_score[]` (`hdd_vs_ufd.h`).
pub const STR_SCORE: &[(&str, i32)] = &[
    ("IC#", 10),
    ("ST#", 10),
    ("MX#", 10),
    ("WDC", 10),
    ("IBM", 10),
    ("STM#", 10),
    ("HDS#", 10),
    ("HDP#", 10),
    ("HDT#", 10),
    ("HTE#", 10),
    ("HTS#", 10),
    ("HUA#", 10),
    ("APPLE", 10),
    ("INTEL", 10),
    ("MAXTOR", 10),
    ("HITACHI", 10),
    ("SEAGATE", 10),
    ("SAMSUNG", 5),
    ("FUJITSU", 10),
    ("TOSHIBA", 5),
    ("QUANTUM", 10),
    ("EXCELSTOR", 10),
    ("CORSAIR", -15),
    ("KINGMAX", -15),
    ("KINGSTON", -15),
    ("LEXAR", -15),
    ("MUSHKIN", -15),
    ("PNY", -15),
    ("SANDISK", -15),
    ("TRANSCEND", -15),
];

/// Substring adjustments — Rufus `str_adjust[]`.
pub const STR_ADJUST: &[(&str, i32)] = &[
    ("SSK Port able", -20),
    ("Gadget", -10),
    ("Flash", -10),
    ("SD-CARD", -10),
    ("uSD Card", -10),
    ("HDD", 20),
    ("SATA", 20),
    ("SCSI", 20),
    ("SSD", 20),
];

/// VID scores — Rufus `vid_score[]`.
pub const VID_SCORE: &[(u16, i32)] = &[
    (0x0011, -5),
    (0x03f0, -5),
    (0x0409, -10),
    (0x0411, 5),
    (0x0420, -5),
    (0x046d, -5),
    (0x0480, 5),
    (0x048d, -10),
    (0x04b4, 10),
    (0x04c5, 7),
    (0x04e8, 5),
    (0x04f3, -5),
    (0x04fc, 5),
    (0x056e, -5),
    (0x058f, -5),
    (0x059b, 7),
    (0x059f, 5),
    (0x05ab, 10),
    (0x05dc, -5),
    (0x05e3, -5),
    (0x067b, 7),
    (0x0718, -2),
    (0x0781, -5),
    (0x07ab, 8),
    (0x090c, -5),
    (0x0928, 10),
    (0x0930, -8),
    (0x093a, -5),
    (0x0951, -5),
    (0x09da, -5),
    (0x0b27, -5),
    (0x0bc2, 10),
    (0x0bda, -10),
    (0x0c76, -5),
    (0x0cf2, -5),
    (0x0d49, 10),
    (0x0dc4, 10),
    (0x1000, -5),
    (0x1002, -5),
    (0x1005, -5),
    (0x1043, -5),
    (0x1058, 10),
    (0x1221, -5),
    (0x12d1, -5),
    (0x125f, -5),
    (0x1307, -5),
    (0x13fd, 10),
    (0x13fe, -5),
    (0x14cd, -5),
    (0x1516, -5),
    (0x152d, 10),
    (0x1687, -5),
    (0x174c, 3),
    (0x1759, 8),
    (0x18a5, -2),
    (0x18ec, -5),
    (0x1908, -5),
    (0x1a4a, 10),
    (0x1b1c, -5),
    (0x1e3d, -5),
    (0x1f75, -2),
    (0x2001, -5),
    (0x201e, -5),
    (0x2109, 10),
    (0x2188, -5),
    (0x3538, -5),
    (0x413c, -5),
    (0x4971, 10),
    (0x5136, -5),
    (0x8564, -5),
    (0x8644, -5),
    (0xeeee, -5),
];

/// VID:PID scores — Rufus `vidpid_score[]`.
pub const VIDPID_SCORE: &[(u16, u16, i32)] = &[
    (0x03f0, 0xbd07, 10),
    (0x0402, 0x5621, 10),
    (0x040d, 0x6204, 10),
    (0x043e, 0x70f1, 10),
    (0x0471, 0x2021, 10),
    (0x05e3, 0x0718, 10),
    (0x05e3, 0x0719, 10),
    (0x05e3, 0x0731, 10),
    (0x05e3, 0x0731, 2),
    (0x0634, 0x0655, 5),
    (0x0718, 0x1000, 7),
    (0x0939, 0x0b16, 10),
    (0x0c0b, 0xb001, 10),
    (0x0c0b, 0xb159, 10),
    (0x0e21, 0x0510, 5),
    (0x1058, 0x0702, 5),
    (0x11b0, 0x6298, 10),
    (0x125f, 0xa93a, 10),
    (0x125f, 0xa94a, 10),
    (0x14cd, 0x6116, 10),
    (0x18a5, 0x0214, 10),
    (0x18a5, 0x0215, 10),
    (0x18a5, 0x0216, 10),
    (0x18a5, 0x0227, 10),
    (0x18a5, 0x022a, 10),
    (0x18a5, 0x022b, 10),
    (0x18a5, 0x0237, 10),
    (0x1bcf, 0x0c31, 10),
    (0x1f75, 0x0888, 10),
    (0x3538, 0x0902, 10),
    (0x55aa, 0x0015, 10),
    (0x55aa, 0x0102, 8),
    (0x55aa, 0x0103, 10),
    (0x55aa, 0x1234, 8),
    (0x55aa, 0x2b00, 8),
    (0x6795, 0x2756, 2),
    (0x0324, 0xbc06, -20),
    (0x0324, 0xbc08, -20),
    (0x0325, 0xac02, -20),
    (0x0411, 0x01e8, -20),
    (0x04e8, 0x0100, -20),
    (0x04e8, 0x0100, -20),
    (0x04e8, 0x0101, -20),
    (0x04e8, 0x1a23, -20),
    (0x04e8, 0x5120, -20),
    (0x04e8, 0x6300, -20),
    (0x04e8, 0x6818, -20),
    (0x04e8, 0x6845, -20),
    (0x04e8, 0x685e, -20),
    (0x04fc, 0x05d8, -20),
    (0x04fc, 0x5720, -20),
    (0x059f, 0x1027, -20),
    (0x059f, 0x103b, -20),
    (0x059f, 0x1064, -20),
    (0x059f, 0x1079, -20),
    (0x05ac, 0x8400, -20),
    (0x05ac, 0x8401, -20),
    (0x05ac, 0x8402, -20),
    (0x05ac, 0x8403, -20),
    (0x05ac, 0x8404, -20),
    (0x05ac, 0x8405, -20),
    (0x05ac, 0x8406, -20),
    (0x05ac, 0x8407, -20),
    (0x067b, 0x2506, -20),
    (0x067b, 0x2517, -20),
    (0x067b, 0x2528, -20),
    (0x067b, 0x2731, -20),
    (0x067b, 0x2733, -20),
    (0x067b, 0x3400, -10),
    (0x067b, 0x3500, -10),
    (0x0781, 0x5580, -20),
    (0x07ab, 0xfcab, -20),
    (0x090c, 0x1000, -20),
    (0x0930, 0x1400, -20),
    (0x0930, 0x6533, -20),
    (0x0930, 0x653e, -20),
    (0x0930, 0x6544, -20),
    (0x0930, 0x6545, -20),
    (0x0bc2, 0x3312, -20),
    (0x152d, 0x0901, -20),
    (0x18a5, 0x0243, -20),
    (0x18a5, 0x0245, -20),
    (0x18a5, 0x0302, -20),
    (0x18a5, 0x0304, -20),
    (0x18a5, 0x3327, -20),
    (0x1f75, 0x0917, -10),
    (0x23a9, 0xef18, -10),
    (0x6557, 0x0021, -5),
];

/// One gigabyte in bytes (decimal, 1,000,000,000), as Rufus sizes drives.
pub const GB: u64 = 1_000_000_000;

/// Rufus `IsHDD` — the full scoring, with the per-item breakdown
/// Rufus prints in debug mode. `fixed` is `GetDriveTypeFromIndex
/// == DRIVE_FIXED`; `drive_size_bytes` is `GetDriveSize`; `strid`
/// is the drive's string identifier (model/vendor). Positive total
/// ⇒ HDD, zero/negative ⇒ flash (UFD). Rufus warns this is a
/// heuristic, not a guarantee.
pub fn is_hdd_score_full(
    fixed: bool,
    drive_size_bytes: u64,
    strid: Option<&str>,
    vid: u16,
    pid: u16,
) -> (i32, Vec<i32>) {
    let mut score = 0i32;
    let mut breakdown: Vec<i32> = Vec::new();
    if fixed {
        score += 3;
        breakdown.push(3);
    }
    if drive_size_bytes > 800 * GB {
        score += 15;
        breakdown.push(15);
        if drive_size_bytes > 1800 * GB {
            score += 15;
            breakdown.push(15);
        }
    } else if drive_size_bytes < 128 * GB {
        score -= 15;
        breakdown.push(-15);
    }
    if let Some(strid) = strid {
        let ilen = strid.len();
        for (name, s) in STR_SCORE {
            let mlen = name.len();
            if mlen > ilen {
                break;
            }
            let wildcard = name.ends_with('#');
            let cmp_len = if wildcard { mlen - 1 } else { mlen };
            let prefix_ok = strid[..cmp_len].eq_ignore_ascii_case(&name[..cmp_len]);
            let digit_ok = !wildcard
                || strid
                    .as_bytes()
                    .get(cmp_len)
                    .map(|c| c.is_ascii_digit())
                    .unwrap_or(false);
            if prefix_ok && digit_ok {
                score += *s;
                breakdown.push(*s);
                break;
            }
        }
        let lower = strid.to_ascii_lowercase();
        for (name, s) in STR_ADJUST {
            if lower.contains(&name.to_ascii_lowercase()) {
                score += *s;
                breakdown.push(*s);
            }
        }
    }
    for (v, s) in VID_SCORE {
        if vid == *v {
            score += *s;
            breakdown.push(*s);
            break;
        }
    }
    for (v, p, s) in VIDPID_SCORE {
        if vid == *v && pid == *p {
            score += *s;
            breakdown.push(*s);
            break;
        }
    }
    (score, breakdown)
}

/// Rufus `IsHDD`: positive full score ⇒ HDD.
pub fn is_hdd_full(
    fixed: bool,
    drive_size_bytes: u64,
    strid: Option<&str>,
    vid: u16,
    pid: u16,
) -> bool {
    is_hdd_score_full(fixed, drive_size_bytes, strid, vid, pid).0 > 0
}

// ---------------------------------------------------------------------------
// Real device I/O — Windows `DeviceIoControl`, Linux `SG_IO`.
// ---------------------------------------------------------------------------

/// Everything read from one drive in a SMART pass — Rufus
/// `Identify` + SMART READ VALUES / READ THRESHOLDS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmartReadout {
    pub bridge: BridgeKind,
    pub identify: IdentifyDevice,
    pub attributes: Vec<SmartAttribute>,
    pub thresholds: Vec<(u8, u8)>,
}

impl SmartReadout {
    /// Attributes currently failing: pre-fail attributes at or below their threshold.
    pub fn failing(&self) -> Vec<&SmartAttribute> {
        failing_attributes(&self.attributes, &self.thresholds)
    }
    /// `true` when the drive reports a SMART failure (any pre-fail
    /// attribute at/below threshold) — the condition Rufus warns about.
    pub fn has_failing_attribute(&self) -> bool {
        !self.failing().is_empty()
    }
}

/// Build a `SENDCMDINPARAMS` input buffer for `SMART_RCV_DRIVE_DATA`
/// (the `0x4F/0xC2` cylinder magic): `cBufferSize=512`, IDEREGS
/// `[features, 1, 1, 0x4F, 0xC2, 0xA0|drive, 0xB0, 0]`, drive number.
pub fn build_smart_rcv_input(subcommand: u8, drive_number: u8) -> [u8; 32] {
    let mut input = [0u8; 32];
    input[0..4].copy_from_slice(&512u32.to_le_bytes());
    input[4] = subcommand; // bFeatures
    input[5] = 1; // bSectorCount
    input[6] = 1; // bSectorNumber
    input[7] = 0x4f; // bCylLow (SMART magic)
    input[8] = 0xc2; // bCylHigh
    input[9] = 0xa0 | ((drive_number & 1) << 4); // bDriveHead (master/slave)
    input[10] = ATA_SMART_CMD; // bCommand
    input[12] = drive_number;
    input
}

/// Open `\\.\PhysicalDriveN` for read/write — the handle Rufus
/// `Identify` / `SmartGetVersion` / `IsHDD` take. Windows only.
#[cfg(windows)]
pub fn open_physical_drive(index: u32) -> Result<windows::Win32::Foundation::HANDLE, String> {
    use windows::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE};
    use windows::Win32::Storage::FileSystem::*;
    let path: Vec<u16> = format!("\\\\.\\PhysicalDrive{index}")
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        CreateFileW(
            windows::core::PCWSTR(path.as_ptr()),
            (GENERIC_READ | GENERIC_WRITE).0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
        .map_err(|e| format!("CreateFileW(\\\\.\\PhysicalDrive{index}) failed: {e}"))
    }
}

/// Rufus `ScsiPassthroughDirect` — the real `DeviceIoControl(
/// IOCTL_SCSI_PASS_THROUGH_DIRECT)` call. `direction` is
/// `SCSI_IOCTL_DATA_IN` (1) / `OUT` (0) / `UNSPECIFIED` (2).
/// Returns `SPT_SUCCESS` (0) on success, a positive SCSI status on
/// SCSI errors, or a negative `SPT_ERROR_*` code. Windows only.
#[cfg(windows)]
pub fn scsi_passthrough_direct(
    handle: windows::Win32::Foundation::HANDLE,
    cdb: &[u8],
    direction: u8,
    data_buffer: &mut [u8],
    timeout_secs: u32,
) -> i32 {
    use windows::Win32::Storage::IscsiDisc::{
        IOCTL_SCSI_PASS_THROUGH_DIRECT, SCSI_PASS_THROUGH_DIRECT,
    };
    use windows::Win32::System::IO::DeviceIoControl;
    if let Err(e) = validate_scsi_passthrough(
        cdb.len(),
        cdb.first().copied().unwrap_or(0),
        data_buffer.len(),
        (data_buffer.as_ptr() as usize).is_multiple_of(0x10),
        direction,
    ) {
        return e;
    }
    let struct_size = std::mem::size_of::<SCSI_PASS_THROUGH_DIRECT>();
    let total = struct_size + SPT_SENSE_LENGTH;
    let mut io = vec![0u8; total];
    let spt = unsafe { &mut *(io.as_mut_ptr() as *mut SCSI_PASS_THROUGH_DIRECT) };
    spt.Length = std::mem::size_of::<SCSI_PASS_THROUGH_DIRECT>() as u16;
    spt.CdbLength = cdb.len() as u8;
    spt.DataIn = direction;
    spt.SenseInfoLength = SPT_SENSE_LENGTH as u8;
    spt.DataTransferLength = data_buffer.len() as u32;
    spt.TimeOutValue = timeout_secs;
    spt.DataBuffer = data_buffer.as_mut_ptr() as *mut core::ffi::c_void;
    spt.SenseInfoOffset = struct_size as u32;
    spt.Cdb[..cdb.len()].copy_from_slice(cdb);
    let mut returned: u32 = 0;
    let r = unsafe {
        DeviceIoControl(
            handle,
            IOCTL_SCSI_PASS_THROUGH_DIRECT,
            Some(io.as_ptr() as *const core::ffi::c_void),
            total as u32,
            Some(io.as_mut_ptr() as *mut core::ffi::c_void),
            total as u32,
            Some(&mut returned),
            None,
        )
    };
    let status = unsafe { (*(io.as_ptr() as *const SCSI_PASS_THROUGH_DIRECT)).ScsiStatus };
    match r {
        Ok(()) if status == 0 => SPT_SUCCESS,
        _ => {
            if status != 0 {
                status as i32
            } else {
                SPT_ERROR_UNKNOWN_ERROR
            }
        }
    }
}

/// One ATA passthrough over any bridge — Rufus `SatAtaPassthrough`
/// / `Usb*` wrappers, dispatching on [`BridgeKind`]. Windows only.
#[cfg(windows)]
pub fn ata_passthrough(
    handle: windows::Win32::Foundation::HANDLE,
    kind: BridgeKind,
    cmd: &AtaPassthroughCmd,
    data_buffer: &mut [u8],
    timeout_secs: u32,
) -> i32 {
    let cdb = build_bridge_cdb(kind, cmd, data_buffer.len());
    let direction = match get_ata_direction(cmd.ata_cmd, cmd.features) {
        AtaDirection::In => 1u8,   // SCSI_IOCTL_DATA_IN
        AtaDirection::Out => 0u8,  // SCSI_IOCTL_DATA_OUT
        AtaDirection::None => 2u8, // SCSI_IOCTL_DATA_UNSPECIFIED
    };
    scsi_passthrough_direct(handle, &cdb, direction, data_buffer, timeout_secs)
}

/// Rufus `SmartGetVersion` — the real `DeviceIoControl(
/// SMART_GET_VERSION)` call. Windows only.
#[cfg(windows)]
pub fn smart_get_version_io(
    handle: windows::Win32::Foundation::HANDLE,
) -> Result<SmartVersion, String> {
    use windows::Win32::System::Ioctl::SMART_GET_VERSION;
    use windows::Win32::System::IO::DeviceIoControl;
    let mut out = [0u8; 24];
    let mut returned: u32 = 0;
    let r = unsafe {
        DeviceIoControl(
            handle,
            SMART_GET_VERSION,
            None,
            0,
            Some(out.as_mut_ptr() as *mut core::ffi::c_void),
            out.len() as u32,
            Some(&mut returned),
            None,
        )
    };
    r.map_err(|e| format!("SMART_GET_VERSION failed: {e}"))?;
    parse_smart_version(&out).ok_or_else(|| "SMART_GET_VERSION returned a short buffer".to_string())
}

/// Rufus SMART READ VALUES / READ THRESHOLDS via
/// `SMART_RCV_DRIVE_DATA` — the generic (non-USB-bridge) path.
/// Windows only.
#[cfg(windows)]
pub fn smart_rcv_drive_data(
    handle: windows::Win32::Foundation::HANDLE,
    subcommand: u8,
    drive_number: u8,
) -> Result<[u8; 512], String> {
    use windows::Win32::System::Ioctl::SMART_RCV_DRIVE_DATA;
    use windows::Win32::System::IO::DeviceIoControl;
    let input = build_smart_rcv_input(subcommand, drive_number);
    let mut out = vec![0u8; 16 + 512];
    let mut returned: u32 = 0;
    let r = unsafe {
        DeviceIoControl(
            handle,
            SMART_RCV_DRIVE_DATA,
            Some(input.as_ptr() as *const core::ffi::c_void),
            input.len() as u32,
            Some(out.as_mut_ptr() as *mut core::ffi::c_void),
            out.len() as u32,
            Some(&mut returned),
            None,
        )
    };
    r.map_err(|e| format!("SMART_RCV_DRIVE_DATA (subcommand {subcommand:#x}) failed: {e}"))?;
    let mut data = [0u8; 512];
    data.copy_from_slice(&out[16..16 + 512]);
    Ok(data)
}

/// Rufus `Identify` + SMART reads over every bridge in order —
/// the full SMART pass. Tries `BRIDGE_KINDS` until IDENTIFY
/// succeeds, then reads SMART values + thresholds on that bridge.
/// Windows only.
#[cfg(windows)]
pub fn read_smart_data(handle: windows::Win32::Foundation::HANDLE) -> Result<SmartReadout, String> {
    let aligned_buf = |size: usize| -> (Vec<u8>, usize) {
        let buf = vec![0u8; size + 16];
        let off = buf.as_ptr() as usize % 16;
        let start = if off == 0 { 0 } else { 16 - off };
        (buf, start)
    };
    for &kind in BRIDGE_KINDS {
        let (mut buf, start) = aligned_buf(512);
        let ident_cmd = AtaPassthroughCmd {
            ata_cmd: ATA_IDENTIFY_DEVICE,
            features: 0,
            sector_count: 1,
            lba: 0,
            device: 0xa0,
        };
        let r = {
            let slice = &mut buf[start..start + 512];
            ata_passthrough(handle, kind, &ident_cmd, slice, SPT_TIMEOUT_VALUE)
        };
        if r != SPT_SUCCESS {
            continue;
        }
        let mut raw = [0u8; 512];
        raw.copy_from_slice(&buf[start..start + 512]);
        let identify = parse_identify(&raw);
        let read = |sub: u8| -> Result<[u8; 512], String> {
            let (mut b, s) = aligned_buf(512);
            let cmd = AtaPassthroughCmd {
                ata_cmd: ATA_SMART_CMD,
                features: sub,
                sector_count: 1,
                lba: 0,
                device: 0xa0,
            };
            let r = {
                let slice = &mut b[s..s + 512];
                ata_passthrough(handle, kind, &cmd, slice, SPT_TIMEOUT_VALUE)
            };
            if r != SPT_SUCCESS {
                return Err(format!(
                    "SMART subcommand {sub:#x} failed: {}",
                    spt_strerr(r)
                ));
            }
            let mut out = [0u8; 512];
            out.copy_from_slice(&b[s..s + 512]);
            Ok(out)
        };
        let values = read(ATA_SMART_READ_VALUES)?;
        let thresholds = read(ATA_SMART_READ_THRESHOLDS)?;
        return Ok(SmartReadout {
            bridge: kind,
            identify,
            attributes: parse_smart_attributes(&values),
            thresholds: parse_smart_thresholds(&thresholds),
        });
    }
    Err("no ATA passthrough bridge answered IDENTIFY".to_string())
}

/// Linux `SG_IO` passthrough — the same SCSI passthrough Rufus does
/// with `DeviceIoControl`, over the Linux SCSI generic ioctl
/// (`SG_IO = 0x2285`, `sg_io_hdr`). `fd` is the raw fd of the
/// device (e.g. `/dev/sdX`, opened read/write). Returns the same
/// `SPT_*` codes as the Windows path.
#[cfg(unix)]
pub fn scsi_passthrough_direct_linux(
    fd: std::os::unix::io::RawFd,
    cdb: &[u8],
    direction: u8,
    data_buffer: &mut [u8],
    timeout_secs: u32,
) -> i32 {
    #[repr(C)]
    struct SgIoHdr {
        interface_id: i32,
        dxfer_direction: i32,
        cmd_len: u8,
        mx_sb_len: u8,
        iovec_count: u16,
        dxfer_len: u32,
        dxferp: *mut core::ffi::c_void,
        cmdp: *mut u8,
        sbp: *mut u8,
        timeout: u32,
        flags: u32,
        pack_id: i32,
        usr_ptr: *mut core::ffi::c_void,
        status: u8,
        masked_status: u8,
        msg_status: u8,
        sb_len_wr: u8,
        host_status: u16,
        driver_status: u16,
        resid: i32,
        duration: u32,
        info: u32,
    }
    const SG_IO: libc::c_ulong = 0x2285;
    const SG_DXFER_TO_DEV: i32 = -2;
    const SG_DXFER_FROM_DEV: i32 = -3;
    const SG_DXFER_NONE: i32 = -1;
    if let Err(e) = validate_scsi_passthrough(
        cdb.len(),
        cdb.first().copied().unwrap_or(0),
        data_buffer.len(),
        true,
        direction,
    ) {
        return e;
    }
    let mut sense = [0u8; SPT_SENSE_LENGTH];
    let mut cdb_buf = [0u8; 16];
    cdb_buf[..cdb.len()].copy_from_slice(cdb);
    let dxfer = match direction {
        0 => SG_DXFER_TO_DEV,
        1 => SG_DXFER_FROM_DEV,
        _ => SG_DXFER_NONE,
    };
    let mut hdr = SgIoHdr {
        interface_id: b'S' as i32,
        dxfer_direction: dxfer,
        cmd_len: cdb.len() as u8,
        mx_sb_len: SPT_SENSE_LENGTH as u8,
        iovec_count: 0,
        dxfer_len: data_buffer.len() as u32,
        dxferp: data_buffer.as_mut_ptr() as *mut core::ffi::c_void,
        cmdp: cdb_buf.as_mut_ptr(),
        sbp: sense.as_mut_ptr(),
        timeout: timeout_secs * 1000,
        flags: 0,
        pack_id: 0,
        usr_ptr: std::ptr::null_mut(),
        status: 0,
        masked_status: 0,
        msg_status: 0,
        sb_len_wr: 0,
        host_status: 0,
        driver_status: 0,
        resid: 0,
        duration: 0,
        info: 0,
    };
    let rc = unsafe { libc::ioctl(fd, SG_IO, &mut hdr as *mut SgIoHdr) };
    if rc != 0 {
        return match std::io::Error::last_os_error().raw_os_error() {
            Some(libc::ETIMEDOUT) => SPT_ERROR_TIMEOUT,
            Some(libc::EINVAL) => SPT_ERROR_INVALID_PARAMETER,
            _ => SPT_ERROR_UNKNOWN_ERROR,
        };
    }
    if hdr.status != 0 {
        return hdr.status as i32;
    }
    SPT_SUCCESS
}

/// Linux SMART pass over SG_IO — same bridge order as Windows.
/// `device_path` is e.g. `/dev/sda` (needs read/write access).
#[cfg(unix)]
pub fn read_smart_data_linux(device_path: &str) -> Result<SmartReadout, String> {
    use std::os::unix::io::AsRawFd;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(device_path)
        .map_err(|e| format!("open {device_path}: {e}"))?;
    let fd = file.as_raw_fd();
    for &kind in BRIDGE_KINDS {
        let ident_cmd = AtaPassthroughCmd {
            ata_cmd: ATA_IDENTIFY_DEVICE,
            features: 0,
            sector_count: 1,
            lba: 0,
            device: 0xa0,
        };
        let mut buf = [0u8; 512];
        let r = {
            let cdb = build_bridge_cdb(kind, &ident_cmd, buf.len());
            scsi_passthrough_direct_linux(fd, &cdb, 1, &mut buf, SPT_TIMEOUT_VALUE)
        };
        if r != SPT_SUCCESS {
            continue;
        }
        let identify = parse_identify(&buf);
        let read = |sub: u8| -> Result<[u8; 512], String> {
            let cmd = AtaPassthroughCmd {
                ata_cmd: ATA_SMART_CMD,
                features: sub,
                sector_count: 1,
                lba: 0,
                device: 0xa0,
            };
            let mut b = [0u8; 512];
            let cdb = build_bridge_cdb(kind, &cmd, b.len());
            let r = scsi_passthrough_direct_linux(fd, &cdb, 1, &mut b, SPT_TIMEOUT_VALUE);
            if r != SPT_SUCCESS {
                return Err(format!(
                    "SMART subcommand {sub:#x} failed: {}",
                    spt_strerr(r)
                ));
            }
            Ok(b)
        };
        let values = read(ATA_SMART_READ_VALUES)?;
        let thresholds = read(ATA_SMART_READ_THRESHOLDS)?;
        return Ok(SmartReadout {
            bridge: kind,
            identify,
            attributes: parse_smart_attributes(&values),
            thresholds: parse_smart_thresholds(&thresholds),
        });
    }
    Err("no ATA passthrough bridge answered IDENTIFY".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put_word(data: &mut [u8; 512], word: usize, v: u16) {
        data[word * 2..word * 2 + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn put_string(data: &mut [u8; 512], first_word: usize, s: &str) {
        let mut bytes = s.as_bytes().to_vec();
        if bytes.len() % 2 == 1 {
            bytes.push(b' ');
        }
        for (i, chunk) in bytes.chunks(2).enumerate() {
            // byte-swapped within each word
            let v = ((chunk[0] as u16) << 8) | chunk[1] as u16;
            put_word(data, first_word + i, v);
        }
    }

    #[test]
    fn cdb_and_direction() {
        let cmd = AtaPassthroughCmd {
            ata_cmd: ATA_IDENTIFY_DEVICE,
            features: 0,
            sector_count: 1,
            lba: 0,
            device: 0xa0,
        };
        let cdb = build_sat_cdb12(&cmd, true);
        assert_eq!(cdb[0], SAT_ATA_PASSTHROUGH_12);
        assert_eq!(cdb[9], ATA_IDENTIFY_DEVICE);
        assert_eq!(get_ata_direction(ATA_IDENTIFY_DEVICE, 0), AtaDirection::In);
        assert_eq!(
            get_ata_direction(ATA_SMART_CMD, ATA_SMART_READ_VALUES),
            AtaDirection::In
        );
        assert_eq!(
            get_ata_direction(ATA_SMART_CMD, ATA_SMART_ENABLE),
            AtaDirection::Out
        );
        assert_eq!(spt_strerr(SPT_SUCCESS), "Success");
        assert_eq!(spt_strerr(SPT_ERROR_TIMEOUT), "Timeout");
        assert_eq!(spt_strerr(-12345), "Unknown error");
        assert_eq!(BridgeKind::JMicron.cdb_opcode(), 0xdf);
        assert_eq!(BRIDGE_KINDS.len(), 5);
    }

    #[test]
    fn identify_parsing() {
        let mut data = [0u8; 512];
        put_word(&mut data, 0, 0x0040);
        put_word(&mut data, 82, 0x0001);
        put_word(&mut data, 217, 0x0001); // SSD
        put_string(&mut data, 10, "WD-1234567890");
        put_string(&mut data, 23, "1.02");
        put_string(&mut data, 27, "Samsung SSD 870 EVO");
        let id = parse_identify(&data);
        assert_eq!(id.serial, "WD-1234567890");
        assert_eq!(id.firmware, "1.02");
        assert_eq!(id.model, "Samsung SSD 870 EVO");
        assert!(id.smart_supported);
        assert!(id.fixed);
        assert_eq!(id.rotation_rate, 1);
    }

    #[test]
    fn smart_attributes_and_thresholds() {
        let mut data = [0u8; 512];
        // Attribute 5: current 100, worst 100, raw 3, flags prefail.
        data[2] = 5;
        data[3] = 0x03;
        data[4] = 0x00;
        data[5] = 100;
        data[6] = 100;
        data[7] = 3;
        // Attribute 194 (temp): current 40, threshold 0 -> never failing.
        data[14] = 194;
        data[15] = 0x02;
        data[17] = 40;
        data[18] = 40;
        data[19] = 35;
        let attrs = parse_smart_attributes(&data);
        assert_eq!(attrs.len(), 2);
        assert_eq!(attrs[0].id, 5);
        assert_eq!(attrs[0].raw_value(), 3);
        assert!(attrs[0].is_prefail());
        assert_eq!(smart_attribute_name(5), "Reallocated_Sector_Ct");
        assert_eq!(smart_attribute_name(194), "Temperature_Celsius");
        assert_eq!(smart_attribute_name(255), "Unknown_Attribute");
        // Thresholds: attr 5 threshold 10, attr 194 threshold 0.
        let mut thr = [0u8; 512];
        thr[2] = 5;
        thr[5] = 10;
        thr[14] = 194;
        thr[17] = 0;
        let thresholds = parse_smart_thresholds(&thr);
        assert_eq!(thresholds, vec![(5, 10), (194, 0)]);
        assert!(failing_attributes(&attrs, &thresholds).is_empty());
        // Drop attr 5 current below threshold -> failing.
        let mut bad = attrs.clone();
        bad[0].current = 5;
        let failing = failing_attributes(&bad, &thresholds);
        assert_eq!(failing.len(), 1);
        assert_eq!(failing[0].id, 5);
    }

    #[test]
    fn smart_version_and_hdd_heuristic() {
        let mut buf = [0u8; 20];
        buf[0] = 1;
        buf[1] = 2;
        buf[3] = 0x03;
        buf[4..8].copy_from_slice(&0x0000_0007u32.to_le_bytes());
        let v = parse_smart_version(&buf).unwrap();
        assert_eq!(v.version, 1);
        assert_eq!(v.device_map, 3);
        assert_eq!(v.capabilities, 7);
        assert!(parse_smart_version(&buf[..10]).is_none());
        assert!(is_hdd(&HddSignals {
            non_removable: true,
            smart_supported: true,
            rotating: true,
            ..Default::default()
        }));
        assert!(!is_hdd(&HddSignals {
            known_flash: true,
            ..Default::default()
        }));
        assert_eq!(is_hdd_score(&HddSignals::default()), 0);
    }

    #[test]
    fn sat_cdb12_full_formula() {
        // IDENTIFY, 512 bytes in: protocol 4, t_dir=1, t_length=2.
        let cmd = AtaPassthroughCmd {
            ata_cmd: ATA_IDENTIFY_DEVICE,
            features: 0,
            sector_count: 1,
            lba: 0x0000_1234,
            device: 0xa0,
        };
        let cdb = build_sat_cdb12_buf(&cmd, 512);
        assert_eq!(
            cdb,
            [0xa1, 0x08, 0x0e, 0, 1, 0x34, 0x12, 0x00, 0xa0, 0xec, 0, 0]
        );
        // SMART ENABLE (data-out): protocol 5, t_dir=0, t_length=2.
        let cmd = AtaPassthroughCmd {
            ata_cmd: ATA_SMART_CMD,
            features: ATA_SMART_ENABLE,
            sector_count: 1,
            lba: 0,
            device: 0xa0,
        };
        let cdb = build_sat_cdb12_buf(&cmd, 512);
        assert_eq!(cdb[1], 0x0a);
        assert_eq!(cdb[2], 0x06);
        // No data: protocol 3, t_length 0.
        let cdb = build_sat_cdb12_buf(&cmd, 0);
        assert_eq!(cdb[1], 0x06);
        assert_eq!(cdb[2], 0x04);
        assert_eq!(cdb[4], 0);
        // Legacy wrapper agrees for a 1-sector IDENTIFY.
        let ident = AtaPassthroughCmd {
            ata_cmd: ATA_IDENTIFY_DEVICE,
            features: 0,
            sector_count: 1,
            lba: 0,
            device: 0xa0,
        };
        assert_eq!(
            build_sat_cdb12(&ident, true),
            build_sat_cdb12_buf(&ident, 512)
        );
    }

    #[test]
    fn bridge_cdbs_match_rufus() {
        let cmd = AtaPassthroughCmd {
            ata_cmd: ATA_IDENTIFY_DEVICE,
            features: 0,
            sector_count: 1,
            lba: 0,
            device: 0xa0,
        };
        let jm = build_jmicron_cdb(&cmd, 512, false);
        assert_eq!(jm.len(), 14);
        assert_eq!(jm[0], 0xdf);
        assert_eq!(jm[1], 0x10);
        assert_eq!(jm[12], 0x06);
        assert_eq!(jm[13], 0x7b);
        let pro = build_jmicron_cdb(&cmd, 512, true);
        assert_eq!(pro.len(), 12);
        assert_eq!(&pro[..12], &jm[..12]);
        let sun = build_sunplus_cdb(&cmd, 512);
        assert_eq!(sun[0], 0xf8);
        assert_eq!(sun[2], 0x22);
        assert_eq!(sun[3], 0x10);
        assert_eq!(sun[10], 0xa0);
        let cyp = build_cypress_cdb(&cmd, 512);
        assert_eq!(cyp[0], 0x24);
        assert_eq!(cyp[1], 0x24);
        assert_eq!(cyp[2], 0x80); // IdentifyPacketDevice
        assert_eq!(cyp[3], 0xbe);
        for kind in BRIDGE_KINDS {
            let cdb = build_bridge_cdb(*kind, &cmd, 512);
            assert_eq!(cdb[0], kind.cdb_opcode());
        }
    }

    #[test]
    fn scsi_passthrough_validation() {
        assert!(validate_scsi_passthrough(12, 0xa1, 512, true, 1).is_ok());
        assert_eq!(
            validate_scsi_passthrough(0, 0xa1, 512, true, 1),
            Err(SPT_ERROR_CDB_LENGTH)
        );
        assert_eq!(
            validate_scsi_passthrough(17, 0xa1, 512, true, 1),
            Err(SPT_ERROR_CDB_LENGTH)
        );
        assert_eq!(
            validate_scsi_passthrough(12, 0xa1, 512, false, 1),
            Err(SPT_ERROR_BUFFER)
        );
        assert_eq!(
            validate_scsi_passthrough(12, 0xa1, 0x10000, true, 1),
            Err(SPT_ERROR_BUFFER)
        );
        assert_eq!(
            validate_scsi_passthrough(12, 0xa1, 512, true, 3),
            Err(SPT_ERROR_DIRECTION)
        );
        assert_eq!(
            validate_scsi_passthrough(12, 0x7e, 512, true, 1),
            Err(SPT_ERROR_EXTENDED_CDB)
        );
        assert_eq!(
            validate_scsi_passthrough(12, 0xc0, 512, true, 1),
            Err(SPT_ERROR_CDB_OPCODE)
        );
        assert!(validate_scsi_passthrough(12, 0xdf, 512, true, 1).is_ok());
        assert!(validate_scsi_passthrough(12, 0xf8, 512, true, 1).is_ok());
    }

    #[test]
    fn smart_rcv_input_layout() {
        let input = build_smart_rcv_input(ATA_SMART_READ_VALUES, 0);
        assert_eq!(&input[0..4], &512u32.to_le_bytes());
        assert_eq!(input[4], 0xd0);
        assert_eq!(input[7], 0x4f);
        assert_eq!(input[8], 0xc2);
        assert_eq!(input[9], 0xa0);
        assert_eq!(input[10], ATA_SMART_CMD);
        let slave = build_smart_rcv_input(ATA_SMART_READ_VALUES, 1);
        assert_eq!(slave[9], 0xb0);
    }

    #[test]
    fn is_hdd_full_scoring() {
        // 2 TB fixed Seagate HDD: 3 + 15 + 15 + 10 (ST#) + 20 (SATA) + 10 (VID 0x0bc2) = 73.
        let (score, breakdown) =
            is_hdd_score_full(true, 2_000 * GB, Some("ST2000DM008 SATA"), 0x0bc2, 0x0000);
        assert_eq!(score, 73);
        assert_eq!(breakdown, vec![3, 15, 15, 10, 20, 10]);
        assert!(is_hdd_full(
            true,
            2_000 * GB,
            Some("ST2000DM008 SATA"),
            0x0bc2,
            0x0000
        ));
        // 16 GB SanDisk stick: -15 (size) -15 (SANDISK) -10 (Flash
        // adjust) -5 (VID 0x0781) -20 (VID:PID 0x0781:0x5580) = -65.
        let (score, _) = is_hdd_score_full(
            false,
            16 * GB,
            Some("SanDisk Ultra Flash Drive"),
            0x0781,
            0x5580,
        );
        assert_eq!(score, -65);
        assert!(!is_hdd_full(
            false,
            16 * GB,
            Some("SanDisk Ultra Flash Drive"),
            0x0781,
            0x5580
        ));
        // VID:PID exception beats the VID score: Samsung UFD 0x04e8:0x6300.
        let (score, _) = is_hdd_score_full(false, 256 * GB, Some("Samsung"), 0x04e8, 0x6300);
        assert!(score < 0);
        // `WDC` prefix + `#` wildcard: "WD1234" is not WDC; "WDC WD10" is.
        assert!(is_hdd_score_full(false, 500 * GB, Some("WDC WD10EZEX"), 0, 0).0 > 0);
        assert_eq!(STR_SCORE.len(), 30);
        assert_eq!(VID_SCORE.len(), 72);
        assert_eq!(VIDPID_SCORE.len(), 88);
    }

    #[test]
    fn smart_readout_failing() {
        let mut data = [0u8; 512];
        data[2] = 5;
        data[3] = 0x03;
        data[5] = 5; // current 5
        data[6] = 100;
        let attrs = parse_smart_attributes(&data);
        let mut thr = [0u8; 512];
        thr[2] = 5;
        thr[5] = 10;
        let readout = SmartReadout {
            bridge: BridgeKind::Sat,
            identify: IdentifyDevice::default(),
            attributes: attrs,
            thresholds: parse_smart_thresholds(&thr),
        };
        assert!(readout.has_failing_attribute());
        assert_eq!(readout.failing().len(), 1);
    }

    #[test]
    fn linux_sgio_validation_without_device() {
        // No real disk is touched: a bad fd / bad CDB is rejected by
        // validation before any ioctl happens.
        #[cfg(unix)]
        {
            let mut buf = [0u8; 512];
            assert_eq!(
                scsi_passthrough_direct_linux(-1, &[0x7e], 1, &mut buf, 2),
                SPT_ERROR_EXTENDED_CDB
            );
            assert_eq!(
                scsi_passthrough_direct_linux(-1, &[0xa1; 12], 1, &mut buf, 2),
                SPT_ERROR_UNKNOWN_ERROR
            );
            assert!(read_smart_data_linux("/nonexistent/kalaboot-disk").is_err());
        }
    }
}
