//! Windows User Experience — 1:1 port of Rufus `wue.c` (GPLv3).
//!
//! Rufus `wue.c` does three things:
//! * `CreateUnattendXml` — builds the `unattend.xml` answer file from the
//!   Windows User Experience flags (`rufus.h` `UNATTEND_*`);
//! * `GetEditions` / `PopulateWindowsVersion` / `GetUILanguage` — reads
//!   the Windows version, edition list and UI language out of a WIM
//!   image's XML index (via `wimlib` + `ezxml`);
//! * `SetupWinPE` / `SetupWinToGo` / `ApplyWindowsCustomization` /
//!   `SetWinToGoIndex` — the actual on-disk WinPE/Win-To-Go setup.
//!
//! Ported here as pure Rust:
//! * the whole `unattend.xml` generator (`create_unattend_xml`) —
//!   byte-for-byte the same sections Rufus emits, with the same flag
//!   masks; Rufus writes it to a temp file (`GetTempFileNameU`), this
//!   function returns the XML text and lets the caller write it;
//! * the WIM-XML readers as pure string parsing
//!   (`parse_win_version_from_wim_xml`, `parse_editions_from_wim_xml`,
//!   `ui_language_from_wim_xml`);
//! * the WinPE `setupldr.bin` byte patches (`patch_setupldr_crc`,
//!   `patch_rdisk_zero`, `replace_path_in_image`); `setup_winpe`
//!   runs them for BIOS targets from `apply_windows_customization`
//!   / `apply_winpe_fixup`, with `detect_winpe_kind` reading
//!   Rufus' `img_report.winpe` bits off the extracted tree.
//!
//! The parts that need `wimlib`, the live target drive, or DISM are
//! stubs that say so (`populate_windows_version`, `setup_win_to_go`,
//! `apply_windows_customization`): `wimlib` is not a Win32 API and is
//! not a dependency of this crate.
//!
//! Pure Rust except for the `#[cfg(windows)]` stubs; unit-tested on Linux.

// ---------------------------------------------------------------------------
// Flags — Rufus `rufus.h` "Windows User Experience flags and masks".
// ---------------------------------------------------------------------------

/// Bypass the Secure Boot / TPM 2.0 / 4 GiB RAM requirement checks.
pub const UNATTEND_SECUREBOOT_TPM_MINRAM: u32 = 0x00001;
/// Skip the Microsoft-account requirement (local account allowed).
pub const UNATTEND_NO_ONLINE_ACCOUNT: u32 = 0x00004;
/// Disable data collection during OOBE.
pub const UNATTEND_NO_DATA_COLLECTION: u32 = 0x00008;
/// Keep internal drives offline during setup.
pub const UNATTEND_OFFLINE_INTERNAL_DRIVES: u32 = 0x00010;
/// Duplicate the install locale into OOBE.
pub const UNATTEND_DUPLICATE_LOCALE: u32 = 0x00020;
/// Pre-create the local user account.
pub const UNATTEND_SET_USER: u32 = 0x00040;
/// Disable automatic BitLocker device encryption.
pub const UNATTEND_DISABLE_BITLOCKER: u32 = 0x00080;
/// Force Windows S Mode.
pub const UNATTEND_FORCE_S_MODE: u32 = 0x00100;
/// Use the MS 2023 bootloaders.
#[cfg(windows)]
pub const UNATTEND_USE_MS2023_BOOTLOADERS: u32 = 0x00200;
/// Apply the SKU policy.
pub const UNATTEND_APPLY_SKUSIPOLICY: u32 = 0x00400;
/// Silent (unattended) install.
pub const UNATTEND_SILENT_INSTALL: u32 = 0x00800;
/// Quality-of-life enhancements.
pub const UNATTEND_QOL_ENHANCEMENTS: u32 = 0x01000;
/// Mask of all `UNATTEND_*` flag bits.
pub const UNATTEND_FULL_MASK: u32 = 0x01FFF;
/// Special flag for Windows To Go (not part of the XML flags).
#[cfg(windows)]
pub const UNATTEND_WINDOWS_TO_GO: u32 = 0x10000;
/// Pseudo-flag for [`apply_windows_customization`]: the target is a
/// BIOS/MBR stick (Rufus `target_type == TT_BIOS`), so the WinPE
/// fixup (`SetupWinPE`) may run when the extracted image carries
/// WinPE loader files. Not part of the `unattend.xml` flags — like
/// `UNATTEND_WINDOWS_TO_GO`, it rides in the `flags` word and is
/// stripped from XML generation by [`UNATTEND_FULL_MASK`].
#[cfg(windows)]
pub const UNATTEND_BIOS_TARGET: u32 = 0x20000;

/// Flags applied in the WindowsPE setup pass.
pub const UNATTEND_WINPE_SETUP_MASK: u32 = UNATTEND_SECUREBOOT_TPM_MINRAM | UNATTEND_SILENT_INSTALL;
/// Flags applied in the specialize pass (deployment).
pub const UNATTEND_SPECIALIZE_DEPLOYMENT_MASK: u32 =
    UNATTEND_NO_ONLINE_ACCOUNT | UNATTEND_QOL_ENHANCEMENTS;
/// Flags applied in the OOBE shell-setup pass.
pub const UNATTEND_OOBE_SHELL_SETUP_MASK: u32 = UNATTEND_NO_DATA_COLLECTION
    | UNATTEND_SET_USER
    | UNATTEND_DUPLICATE_LOCALE
    | UNATTEND_SILENT_INSTALL;
/// Flags applied in the OOBE international pass.
pub const UNATTEND_OOBE_INTERNATIONAL_MASK: u32 = UNATTEND_DUPLICATE_LOCALE;
/// All flags applied during OOBE.
pub const UNATTEND_OOBE_MASK: u32 = UNATTEND_OOBE_SHELL_SETUP_MASK
    | UNATTEND_OOBE_INTERNATIONAL_MASK
    | UNATTEND_DISABLE_BITLOCKER
    | UNATTEND_SILENT_INSTALL;
/// Flags applied in the offline-servicing pass.
pub const UNATTEND_OFFLINE_SERVICING_MASK: u32 =
    UNATTEND_OFFLINE_INTERNAL_DRIVES | UNATTEND_FORCE_S_MODE;
/// The default WUE selection Rufus ships with.
pub const UNATTEND_DEFAULT_SELECTION_MASK: u32 =
    UNATTEND_SECUREBOOT_TPM_MINRAM | UNATTEND_NO_ONLINE_ACCOUNT | UNATTEND_OFFLINE_INTERNAL_DRIVES;

/// Rufus `bypass_name[]` (`wue.c`): the `LabConfig` values that bypass
/// the Windows 11 TPM / Secure Boot / RAM checks.
pub const BYPASS_NAMES: [&str; 3] = ["BypassTPMCheck", "BypassSecureBootCheck", "BypassRAMCheck"];

/// Rufus `USERNAME_INVALID_CHARS` (`rufus.h`): characters a local
/// account name may not contain; `CreateUnattendXml` replaces them
/// with `'_'` (`filter_chars`).
pub const USERNAME_INVALID_CHARS: &str = "/\\[]:;|=,+*?<>%@&\"";

/// Rufus `unallowed_account_names[]` (`wue.c`): reserved names that may
/// not be used as the local account name.
pub const UNALLOWED_ACCOUNT_NAMES: [&str; 15] = [
    "Administrator",
    "Järjestelmänvalvoja",
    "Administrateur",
    "Rendszergazda",
    "Administrador",
    "Администратор",
    "Administratör",
    "Guest",
    "DefaultAccount",
    "WDAGUtilityAccount",
    "HelpAssistant",
    "KRBTGT",
    "Local",
    "NONE",
    "SYSTEM",
];

/// Processor architecture for `unattend.xml`
/// (`xml_arch_names[]` in Rufus `CreateUnattendXml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnattendArch {
    Amd64,
    Arm64,
}

impl UnattendArch {
    /// `xml_arch_names[]`: `"amd64"`, `"arm64"`.
    pub const fn xml_name(self) -> &'static str {
        // Rufus `xml_arch_names[]` (`CreateUnattendXml`): indexed by
        // the 1-based arch number (`arch--` in Rufus) — [`index`] is
        // exactly that number, so the table stays in sync with it by
        // construction (1 → `"x86"`, 2 → `"amd64"`, 3 → `"arm"`,
        // 4 → `"arm64"`).
        const XML_ARCH_NAMES: [&str; 4] = ["x86", "amd64", "arm", "arm64"];
        XML_ARCH_NAMES[(self.index() - 1) as usize]
    }

    /// Rufus `ARCH_*` numbering (`CreateUnattendXml` takes 1-based arch).
    pub const fn index(self) -> u32 {
        match self {
            UnattendArch::Amd64 => 2,
            UnattendArch::Arm64 => 4,
        }
    }
}

// ---------------------------------------------------------------------------
// unattend.xml — Rufus `CreateUnattendXml` (wue.c).
// ---------------------------------------------------------------------------

/// Inputs to [`create_unattend_xml`]. Rufus reads most of these from
/// globals (`unattend_username`, `unattend_edition_index`,
/// `GetUILanguage()`, the host's time zone / locales); they are explicit
/// parameters here so the generator is pure and testable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnattendOptions {
    pub arch: UnattendArch,
    /// `UNATTEND_*` bitmask.
    pub flags: u32,
    /// `unattend_edition_index` — the `<Value>` of `/IMAGE/INDEX`
    /// (1-based WIM image index).
    pub edition_index: u32,
    /// `unattend_username` — local account name, or empty for none.
    pub username: String,
    /// UI language from the boot.wim index (`GetUILanguage()`, e.g.
    /// `"en-US"`). Used for the WinPE `International-Core-WinPE` pass.
    pub ui_language: String,
    /// Host time-zone key name (`TimeZoneKeyName`, e.g.
    /// `"Bangladesh Standard Time"`). Used when duplicating the locale.
    pub timezone_key: String,
    /// Host keyboard preload locale (registry `Keyboard Layout\Preload\1`).
    pub input_locale: String,
    /// Host system locale (`GetSystemDefaultLCID` → locale name).
    pub system_locale: String,
    /// Host user locale (`GetUserDefaultLCID` → locale name).
    pub user_locale: String,
    /// Host UI language fallback (registry `InstallLanguageFallback`).
    pub ui_language_fallback: String,
}

impl Default for UnattendOptions {
    fn default() -> Self {
        UnattendOptions {
            arch: UnattendArch::Amd64,
            // Rufus ships the WUE dialog with the default selection
            // checked (`UNATTEND_DEFAULT_SELECTION_MASK`).
            flags: UNATTEND_DEFAULT_SELECTION_MASK,
            edition_index: 1,
            username: String::new(),
            ui_language: "en-US".to_string(),
            timezone_key: String::new(),
            input_locale: "en-US".to_string(),
            system_locale: "en-US".to_string(),
            user_locale: "en-US".to_string(),
            ui_language_fallback: "en-US".to_string(),
        }
    }
}

/// Escape text for an XML element body (`&`, `<`, `>`, `"`).
pub fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

fn component_open(out: &mut String, name: &str, arch: &str) {
    out.push_str(&format!(
        "    <component name=\"{name}\" processorArchitecture=\"{arch}\" language=\"neutral\" \
         xmlns:wcm=\"http://schemas.microsoft.com/WMIConfig/2002/State\" \
         xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" \
         publicKeyToken=\"31bf3856ad364e35\" versionScope=\"nonSxS\">\n"
    ));
}

/// Rufus `CreateUnattendXml`: build the `unattend.xml` answer file for
/// `opts`. Returns `None` when no `UNATTEND_*` flag bit is set
/// (pseudo-flags such as `UNATTEND_WINDOWS_TO_GO` do not count —
/// Rufus calls `CreateUnattendXml` with `flags | UNATTEND_WINDOWS_TO_GO`
/// for Win-To-Go, and the XML sections only ever test the masked bits).
///
/// Pass order and contents follow Rufus exactly:
/// * `windowsPE` — `Microsoft-Windows-Setup` (product key stub,
///   silent-install disk configuration, `LabConfig` bypass commands),
///   `Microsoft-Windows-International-Core-WinPE` (UI language);
/// * `specialize` — `Microsoft-Windows-Deployment` (`RunSynchronous`:
///   `BypassNRO`, QoL registry/PowerShell commands);
/// * `oobeSystem` — `Microsoft-Windows-Shell-Setup` (`OOBE` data
///   collection, time zone, local account, `FirstLogonCommands`),
///   `Microsoft-Windows-International-Core`,
///   `Microsoft-Windows-SecureStartup-FilterDriver` /
///   `Microsoft-Windows-EnhancedStorage-Adm` (BitLocker);
/// * `offlineServicing` — `Microsoft-Windows-PartitionManager`
///   (`SanPolicy`), `Microsoft-Windows-CodeIntegrity` (S Mode).
pub fn create_unattend_xml(opts: &UnattendOptions) -> Option<String> {
    // Only the `UNATTEND_*` XML bits select sections: pseudo-flags
    // riding in the `flags` word (`UNATTEND_WINDOWS_TO_GO`,
    // `UNATTEND_BIOS_TARGET`) must not leak into the document.
    let flags = opts.flags & UNATTEND_FULL_MASK;
    if flags == 0 {
        return None;
    }
    let arch = opts.arch.xml_name();
    let mut xml = String::new();
    xml.push_str("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
    xml.push_str("<unattend xmlns=\"urn:schemas-microsoft-com:unattend\">\n");

    // -- windowsPE -------------------------------------------------------
    if flags & UNATTEND_WINPE_SETUP_MASK != 0 {
        xml.push_str("  <settings pass=\"windowsPE\">\n");
        component_open(&mut xml, "Microsoft-Windows-Setup", arch);
        // WinPE complains without a product key. *Any* product key.
        xml.push_str("      <UserData>\n");
        xml.push_str("        <AcceptEula>true</AcceptEula>\n");
        xml.push_str("        <ProductKey>\n");
        xml.push_str("          <Key />\n");
        xml.push_str("        </ProductKey>\n");
        xml.push_str("      </UserData>\n");
        if flags & UNATTEND_SILENT_INSTALL != 0 {
            xml.push_str("      <DiskConfiguration>\n");
            xml.push_str("        <WillShowUI>OnError</WillShowUI>\n");
            if flags & UNATTEND_DISABLE_BITLOCKER != 0 {
                xml.push_str("        <DisableEncryptedDiskProvisioning>true</DisableEncryptedDiskProvisioning>\n");
            }
            // Modify the boot disk (label RUFUS_BOOT) and add a fresh
            // target disk: 260 MB EFI + 16 MB MSR + extended primary.
            xml.push_str("        <Disk wcm:action=\"modify\">\n");
            xml.push_str("          <DiskID>1</DiskID> \n");
            xml.push_str("          <ModifyPartitions>\n");
            xml.push_str("            <ModifyPartition wcm:action=\"modify\">\n");
            xml.push_str("              <Order>1</Order>\n");
            xml.push_str("              <PartitionID>2</PartitionID>\n");
            xml.push_str("              <Label>RUFUS_BOOT</Label>\n");
            xml.push_str("            </ModifyPartition>\n");
            xml.push_str("          </ModifyPartitions>\n");
            xml.push_str("        </Disk>\n");
            xml.push_str("        <Disk wcm:action=\"add\">\n");
            xml.push_str("          <DiskID>0</DiskID> \n");
            xml.push_str("          <WillWipeDisk>true</WillWipeDisk> \n");
            xml.push_str("          <CreatePartitions>\n");
            for (order, (ptype, size)) in [("EFI", "260"), ("MSR", "16"), ("Primary", "")]
                .iter()
                .enumerate()
            {
                xml.push_str("            <CreatePartition wcm:action=\"add\">\n");
                xml.push_str(&format!("              <Order>{}</Order>\n", order + 1));
                xml.push_str(&format!("              <Type>{ptype}</Type>\n"));
                if ptype == &"Primary" {
                    xml.push_str("              <Extend>true</Extend>\n");
                } else {
                    xml.push_str(&format!("              <Size>{size}</Size>\n"));
                }
                xml.push_str("            </CreatePartition>\n");
            }
            xml.push_str("          </CreatePartitions>\n");
            xml.push_str("          <ModifyPartitions>\n");
            xml.push_str("            <ModifyPartition wcm:action=\"add\">\n");
            xml.push_str("              <Order>1</Order>\n");
            xml.push_str("              <PartitionID>1</PartitionID>\n");
            xml.push_str("              <Label>EFI</Label>\n");
            xml.push_str("              <Format>FAT32</Format>\n");
            xml.push_str("            </ModifyPartition>\n");
            xml.push_str("            <ModifyPartition wcm:action=\"add\">\n");
            xml.push_str("              <Order>2</Order>\n");
            xml.push_str("              <PartitionID>3</PartitionID>\n");
            xml.push_str("              <Label>Windows</Label>\n");
            xml.push_str("              <Letter>C</Letter>\n");
            xml.push_str("              <Format>NTFS</Format>\n");
            xml.push_str("            </ModifyPartition>\n");
            xml.push_str("          </ModifyPartitions>\n");
            xml.push_str("        </Disk>\n");
            xml.push_str("      </DiskConfiguration>\n");
            xml.push_str("      <ImageInstall>\n");
            xml.push_str("        <OSImage>\n");
            xml.push_str("          <WillShowUI>OnError</WillShowUI>\n");
            xml.push_str("          <InstallFrom>\n");
            xml.push_str("            <MetaData wcm:action=\"add\">\n");
            xml.push_str("              <Key>/IMAGE/INDEX</Key>\n");
            xml.push_str(&format!(
                "              <Value>{}</Value>\n",
                opts.edition_index
            ));
            xml.push_str("            </MetaData>\n");
            xml.push_str("          </InstallFrom>\n");
            xml.push_str("          <InstallTo>\n");
            xml.push_str("            <DiskID>0</DiskID>\n");
            xml.push_str("            <PartitionID>3</PartitionID>\n");
            xml.push_str("          </InstallTo>\n");
            xml.push_str("        </OSImage>\n");
            xml.push_str("      </ImageInstall>\n");
        }
        if flags & UNATTEND_SECUREBOOT_TPM_MINRAM != 0 {
            xml.push_str("      <RunSynchronous>\n");
            for (i, name) in BYPASS_NAMES.iter().enumerate() {
                xml.push_str("        <RunSynchronousCommand wcm:action=\"add\">\n");
                xml.push_str(&format!("          <Order>{}</Order>\n", i + 1));
                xml.push_str(&format!(
                    "          <Path>reg add HKLM\\SYSTEM\\Setup\\LabConfig /v {name} /t REG_DWORD /d 1 /f</Path>\n"
                ));
                xml.push_str("        </RunSynchronousCommand>\n");
            }
            xml.push_str("      </RunSynchronous>\n");
        }
        xml.push_str("    </component>\n");
        if flags & UNATTEND_SILENT_INSTALL != 0 {
            component_open(&mut xml, "Microsoft-Windows-International-Core-WinPE", arch);
            xml.push_str(&format!(
                "      <UILanguage>{}</UILanguage>\n",
                xml_escape(&opts.ui_language)
            ));
            xml.push_str("    </component>\n");
        }
        xml.push_str("  </settings>\n");
    }

    // -- specialize ------------------------------------------------------
    if flags & UNATTEND_SPECIALIZE_DEPLOYMENT_MASK != 0 {
        let mut commands: Vec<String> = Vec::new();
        if flags & UNATTEND_NO_ONLINE_ACCOUNT != 0 {
            commands.push(
                "reg add \"HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\OOBE\" /v BypassNRO /t REG_DWORD /d 1 /f"
                    .to_string(),
            );
        }
        if flags & UNATTEND_QOL_ENHANCEMENTS != 0 {
            commands.extend(qol_specialize_commands());
        }
        xml.push_str("  <settings pass=\"specialize\">\n");
        component_open(&mut xml, "Microsoft-Windows-Deployment", arch);
        if !commands.is_empty() {
            xml.push_str("      <RunSynchronous>\n");
            for (i, cmd) in commands.iter().enumerate() {
                xml.push_str("        <RunSynchronousCommand wcm:action=\"add\">\n");
                xml.push_str(&format!("          <Order>{}</Order>\n", i + 1));
                // Rufus writes the command raw (fprintf %s, no XML
                // escaping); quotes are legal inside element text.
                xml.push_str(&format!("          <Path>{cmd}</Path>\n"));
                xml.push_str("        </RunSynchronousCommand>\n");
            }
            xml.push_str("      </RunSynchronous>\n");
        }
        xml.push_str("    </component>\n");
        xml.push_str("  </settings>\n");
    }

    // -- oobeSystem ------------------------------------------------------
    if flags & UNATTEND_OOBE_MASK != 0 {
        xml.push_str("  <settings pass=\"oobeSystem\">\n");
        if flags & UNATTEND_OOBE_SHELL_SETUP_MASK != 0 {
            component_open(&mut xml, "Microsoft-Windows-Shell-Setup", arch);
            if flags & (UNATTEND_NO_DATA_COLLECTION | UNATTEND_SILENT_INSTALL) != 0 {
                xml.push_str("      <OOBE>\n");
                xml.push_str("        <HideEULAPage>true</HideEULAPage>\n");
                xml.push_str("        <ProtectYourPC>3</ProtectYourPC>\n");
                if flags & UNATTEND_SILENT_INSTALL != 0 {
                    xml.push_str(
                        "        <HideOnlineAccountScreens>true</HideOnlineAccountScreens>\n",
                    );
                    xml.push_str(
                        "        <HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE>\n",
                    );
                }
                xml.push_str("      </OOBE>\n");
            }
            if flags & UNATTEND_DUPLICATE_LOCALE != 0 && !opts.timezone_key.is_empty() {
                xml.push_str(&format!(
                    "      <TimeZone>{}</TimeZone>\n",
                    xml_escape(&opts.timezone_key)
                ));
            }
            if flags & UNATTEND_SET_USER != 0 {
                if let Some(user) = validated_username(&opts.username) {
                    xml.push_str("      <UserAccounts>\n");
                    xml.push_str("        <LocalAccounts>\n");
                    xml.push_str("          <LocalAccount wcm:action=\"add\">\n");
                    xml.push_str(&format!("            <Name>{}</Name>\n", xml_escape(&user)));
                    xml.push_str(&format!(
                        "            <DisplayName>{}</DisplayName>\n",
                        xml_escape(&user)
                    ));
                    xml.push_str("            <Group>Administrators;Power Users</Group>\n");
                    // Empty password: Base64 UTF-16 "Password".
                    xml.push_str("            <Password>\n");
                    xml.push_str("              <Value>UABhAHMAcwB3AG8AcgBkAA==</Value>\n");
                    xml.push_str("              <PlainText>false</PlainText>\n");
                    xml.push_str("            </Password>\n");
                    xml.push_str("          </LocalAccount>\n");
                    xml.push_str("        </LocalAccounts>\n");
                    xml.push_str("      </UserAccounts>\n");
                }
            }
            // FirstLogonCommands: local-account password change, QoL,
            // SkuSiPolicy. (Rufus builds one shared `commands` list for
            // specialize + oobe; the oobe part is reproduced here.)
            let mut first_logon: Vec<String> = Vec::new();
            if flags & UNATTEND_SET_USER != 0 {
                if let Some(user) = validated_username(&opts.username) {
                    first_logon.push(format!("net user \"{user}\" /logonpasswordchg:yes"));
                    first_logon.push("net accounts /maxpwage:unlimited".to_string());
                }
            }
            if flags & UNATTEND_APPLY_SKUSIPOLICY != 0 {
                first_logon.push(
                    "cmd /c mountvol S: /S &amp;&amp; copy %WINDIR%\\system32\\SecureBootUpdates\\SkuSiPolicy.p7b S:\\EFI\\Microsoft\\Boot &amp;&amp; mountvol S: /D"
                        .to_string(),
                );
            }
            if flags & UNATTEND_QOL_ENHANCEMENTS != 0 {
                first_logon.extend(qol_first_logon_commands());
            }
            if !first_logon.is_empty() {
                xml.push_str("      <FirstLogonCommands>\n");
                for (i, cmd) in first_logon.iter().enumerate() {
                    xml.push_str("        <SynchronousCommand wcm:action=\"add\">\n");
                    xml.push_str(&format!("          <Order>{}</Order>\n", i + 1));
                    // Rufus writes the command raw (fprintf %s). The
                    // SkuSiPolicy command already carries literal
                    // `&amp;&amp;` in its text, as in Rufus.
                    xml.push_str(&format!("          <CommandLine>{cmd}</CommandLine>\n"));
                    xml.push_str("        </SynchronousCommand>\n");
                }
                xml.push_str("      </FirstLogonCommands>\n");
            }
            xml.push_str("    </component>\n");
        }
        if flags & UNATTEND_OOBE_INTERNATIONAL_MASK != 0 {
            component_open(&mut xml, "Microsoft-Windows-International-Core", arch);
            xml.push_str(&format!(
                "      <InputLocale>{}</InputLocale>\n",
                xml_escape(&opts.input_locale)
            ));
            xml.push_str(&format!(
                "      <SystemLocale>{}</SystemLocale>\n",
                xml_escape(&opts.system_locale)
            ));
            xml.push_str(&format!(
                "      <UserLocale>{}</UserLocale>\n",
                xml_escape(&opts.user_locale)
            ));
            xml.push_str(&format!(
                "      <UILanguage>{}</UILanguage>\n",
                xml_escape(&opts.ui_language)
            ));
            xml.push_str(&format!(
                "      <UILanguageFallback>{}</UILanguageFallback>\n",
                xml_escape(&opts.ui_language_fallback)
            ));
            xml.push_str("    </component>\n");
        }
        if flags & UNATTEND_DISABLE_BITLOCKER != 0 {
            component_open(
                &mut xml,
                "Microsoft-Windows-SecureStartup-FilterDriver",
                arch,
            );
            xml.push_str("      <PreventDeviceEncryption>true</PreventDeviceEncryption>\n");
            xml.push_str("    </component>\n");
            component_open(&mut xml, "Microsoft-Windows-EnhancedStorage-Adm", arch);
            xml.push_str(
                "      <TCGSecurityActivationDisabled>1</TCGSecurityActivationDisabled>\n",
            );
            xml.push_str("    </component>\n");
        }
        xml.push_str("  </settings>\n");
    }

    // -- offlineServicing -------------------------------------------------
    if flags & UNATTEND_OFFLINE_SERVICING_MASK != 0 {
        xml.push_str("  <settings pass=\"offlineServicing\">\n");
        if flags & UNATTEND_OFFLINE_INTERNAL_DRIVES != 0 {
            component_open(&mut xml, "Microsoft-Windows-PartitionManager", arch);
            xml.push_str("      <SanPolicy>4</SanPolicy>\n");
            xml.push_str("    </component>\n");
        }
        if flags & UNATTEND_FORCE_S_MODE != 0 {
            component_open(&mut xml, "Microsoft-Windows-CodeIntegrity", arch);
            xml.push_str("      <SkuPolicyRequired>1</SkuPolicyRequired>\n");
            xml.push_str("    </component>\n");
        }
        xml.push_str("  </settings>\n");
    }

    xml.push_str("</unattend>\n");
    Some(xml)
}

/// QoL `RunSynchronous` commands for the `specialize` pass
/// (Rufus `CreateUnattendXml`: disable OneDrive / Outlook / Teams).
fn qol_specialize_commands() -> Vec<String> {
    vec![
        "reg add \"HKLM\\Software\\Policies\\Microsoft\\Windows\\OneDrive\" /v DisableFileSyncNGSC /t REG_DWORD /d 1 /f".to_string(),
        "PowerShell -NonInteractive -WindowStyle Hidden -Command \"Remove-Item -Path $env:SystemRoot\\System32\\OneDriveSetup.exe -Force -Confirm:$false; Remove-Item -Path $env:SystemRoot\\SysWOW64\\OneDriveSetup.exe -Force -Confirm:$false;\"".to_string(),
        "PowerShell -NonInteractive -WindowStyle Hidden -Command \"Get-AppxProvisionedPackage -Online | Where-Object {$_.PackageName -like '*Outlook*'} | Remove-AppxProvisionedPackage -Online\"".to_string(),
        "PowerShell -NonInteractive -WindowStyle Hidden -Command \"Get-AppxPackage -AllUsers *Outlook* | Remove-AppxPackage -AllUsers\"".to_string(),
        "PowerShell -NonInteractive -WindowStyle Hidden -Command \"Get-AppxProvisionedPackage -Online | Where-Object {$_.PackageName -like '*Teams*'} | Remove-AppxProvisionedPackage -Online\"".to_string(),
        "PowerShell -NonInteractive -WindowStyle Hidden -Command \"Get-AppxPackage -AllUsers *Teams* | Remove-AppxPackage -AllUsers\"".to_string(),
    ]
}

/// QoL `FirstLogonCommands` for the `oobeSystem` pass (Rufus
/// `CreateUnattendXml`: Fast Startup / Copilot / Search / consumer
/// features / News / Teams / Outlook taskbar / Edge first run / Start
/// layout / classic context menu). The long `VisiblePlaces` PowerShell
/// command is included verbatim from Rufus.
fn qol_first_logon_commands() -> Vec<String> {
    vec![
        "reg add \"HKLM\\System\\CurrentControlSet\\Control\\Session Manager\\Power\" /v HiberbootEnabled /t REG_DWORD /d 0 /f".to_string(),
        "reg add \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced\" /v ShowCopilotButton /t REG_DWORD /d 0 /f".to_string(),
        "reg add \"HKLM\\Software\\Policies\\Microsoft\\Windows\\WindowsCopilot\" /v TurnOffWindowsCopilot /t REG_DWORD /d 1 /f".to_string(),
        "reg add \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Search\" /v SearchboxTaskbarMode /t REG_DWORD /d 1 /f".to_string(),
        "reg add \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Search\" /v SearchboxTaskbarModeCache /t REG_DWORD /d 1 /f".to_string(),
        "reg add \"HKLM\\Software\\Policies\\Microsoft\\Windows\\CloudContent\" /v DisableWindowsConsumerFeatures /t REG_DWORD /d 1 /f".to_string(),
        "reg add \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager\" /v SystemPaneSuggestionsEnabled /t REG_DWORD /d 0 /f".to_string(),
        "reg add \"HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Search\" /v BingSearchEnabled /t REG_DWORD /d 0 /f".to_string(),
        "reg add \"HKLM\\Software\\Policies\\Microsoft\\Windows\\Device Metadata\" /v PreventDeviceMetadataFromNetwork /t REG_DWORD /d 1 /f".to_string(),
        "reg add \"HKLM\\Software\\Policies\\Microsoft\\Dsh\" /v AllowNewsAndInterests /t REG_DWORD /d 0 /f".to_string(),
        "reg add \"HKLM\\Software\\Policies\\Microsoft\\Windows\\Windows Feeds\" /v EnableFeeds /t REG_DWORD /d 0 /f".to_string(),
        "reg add \"HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Communications\" /v ConfigureChatAutoInstall /t REG_DWORD /d 0 /f".to_string(),
        "reg add \"HKLM\\Software\\Policies\\Microsoft\\Windows\\CloudContent\" /v DisableCloudOptimizedContent /t REG_DWORD /d 1 /f".to_string(),
        "reg add \"HKLM\\Software\\Policies\\Microsoft\\Edge\" /v HideFirstRunExperience /t REG_DWORD /d 1 /f".to_string(),
        "reg add \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced\" /v Start_Layout /t REG_DWORD /d 1 /f".to_string(),
        "PowerShell -NonInteractive -WindowStyle Hidden -Command \"Set-ItemProperty -Path 'Registry::HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Start' -Name 'VisiblePlaces' -Value $([convert]::FromBase64String('ztU0LVr6Q0WC8iLm6vd3PC+zZ+PeiVVDv85h83sYqTe8JIoUDNaJQqCAbtm7okiCRIF1/g0IrkKL2jTtl7ZjlEqwvXRK+WhPi9ZDmAcdqLyGCHNSqlFDQp97J3ZYRlnU')) -Type 'Binary'\"".to_string(),
        "reg add \"HKCU\\Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\\InprocServer32\" /ve /t REG_SZ /d \"\" /f".to_string(),
    ]
}

/// Trim leading/trailing whitespace and replace
/// `USERNAME_INVALID_CHARS` with `'_'` (Rufus `trim` +
/// `filter_chars` in `CreateUnattendXml`).
/// Returns `(sanitized_name, was_changed)`.
pub fn sanitize_username(name: &str) -> (String, bool) {
    let trimmed = name.trim();
    let mut out = String::with_capacity(trimmed.len());
    let mut changed = trimmed != name;
    for c in trimmed.chars() {
        if USERNAME_INVALID_CHARS.contains(c) {
            out.push('_');
            changed = true;
        } else {
            out.push(c);
        }
    }
    (out, changed)
}

/// Is this name allowed as a local account? Rufus `CreateUnattendXml`
/// refuses `UNALLOWED_ACCOUNT_NAMES` (case-insensitive) and empty names.
pub fn is_allowed_account_name(name: &str) -> bool {
    let (clean, _) = sanitize_username(name);
    if clean.is_empty() {
        return false;
    }
    !UNALLOWED_ACCOUNT_NAMES
        .iter()
        .any(|bad| clean.eq_ignore_ascii_case(bad))
}

/// Username after Rufus' trim/filter/allow-list checks, or `None` when
/// the option must be ignored (empty or disallowed name).
pub fn validated_username(name: &str) -> Option<String> {
    if is_allowed_account_name(name) {
        Some(sanitize_username(name).0)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// WIM XML readers — Rufus `PopulateWindowsVersionFromXml`, `GetEditions`,
// `GetUILanguage` (wue.c). The XML comes from `wimlib_get_xml_data`;
// the parsing below is the pure part (ezxml queries replaced by a small
// tag scanner — no XML library is available in this crate).
// ---------------------------------------------------------------------------

/// Windows version as Rufus reports it (`img_report.win_version`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WinVersion {
    pub major: u16,
    pub minor: u16,
    pub build: u16,
    pub revision: u16,
}

impl WinVersion {
    /// Marketing name from the adjusted version (Rufus adjustment rules
    /// are applied in [`parse_win_version_from_wim_xml`]).
    pub fn display_name(&self) -> String {
        if self.major == 11 {
            format!("Windows 11 (build {})", self.build)
        } else if self.major == 10 {
            format!("Windows 10 (build {})", self.build)
        } else if self.major != 0 {
            format!(
                "Windows {}.{} (build {})",
                self.major, self.minor, self.build
            )
        } else {
            "Unknown Windows version".to_string()
        }
    }
}

/// Find the `n`-th (0-based) `<IMAGE ...>…</IMAGE>` block in WIM XML.
/// Returns the block's byte range.
fn nth_image_block(xml: &str, n: usize) -> Option<&str> {
    let mut start = 0usize;
    let mut seen = 0usize;
    loop {
        let open = xml[start..].find("<IMAGE")? + start;
        let body_start = xml[open..].find('>')? + open + 1;
        let close = xml[body_start..].find("</IMAGE>")? + body_start;
        if seen == n {
            return Some(&xml[body_start..close]);
        }
        seen += 1;
        start = close + "</IMAGE>".len();
    }
}

/// Extract `<TAG>value</TAG>` from `block` (first occurrence).
fn tag_value<'a>(block: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let s = block.find(&open)? + open.len();
    let e = block[s..].find(&close)? + s;
    Some(block[s..e].trim())
}

/// Extract `<TAG>value</TAG>` nested under `<PARENT>…</PARENT>`.
fn nested_tag_value<'a>(block: &'a str, parent: &str, tag: &str) -> Option<&'a str> {
    let open = format!("<{parent}>");
    let close = format!("</{parent}>");
    let s = block.find(&open)? + open.len();
    let e = block[s..].find(&close)? + s;
    tag_value(&block[s..e], tag)
}

fn atoi(s: Option<&str>) -> u16 {
    s.and_then(|v| v.parse::<u16>().ok()).unwrap_or(0)
}

/// Rufus `PopulateWindowsVersionFromXml`: read `IMAGE[index]/WINDOWS/
/// VERSION/{MAJOR,MINOR,BUILD,SPBUILD}` and apply Rufus' adjustments:
/// major ≤ 5 (XP and earlier) → unsupported (0); 6.0 (Vista) → 0;
/// 6.1 → Windows 7; 6.2 → Windows 8; 6.3 → Windows 8.1; 6.4 →
/// Windows 10; 10 with build > 20000 → Windows 11.
pub fn parse_win_version_from_wim_xml(xml: &str, index: usize) -> WinVersion {
    let Some(block) = nth_image_block(xml, index) else {
        return WinVersion::default();
    };
    let Some(win) = ({
        let open = "<WINDOWS>";
        let close = "</WINDOWS>";
        let s = block.find(open).map(|i| i + open.len());
        let e = s.and_then(|s| block[s..].find(close).map(|j| s + j));
        match (s, e) {
            (Some(s), Some(e)) => Some(&block[s..e]),
            _ => None,
        }
    }) else {
        return WinVersion::default();
    };
    let Some(ver) = ({
        let open = "<VERSION>";
        let close = "</VERSION>";
        let s = win.find(open).map(|i| i + open.len());
        let e = s.and_then(|s| win[s..].find(close).map(|j| s + j));
        match (s, e) {
            (Some(s), Some(e)) => Some(&win[s..e]),
            _ => None,
        }
    }) else {
        return WinVersion::default();
    };
    let mut v = WinVersion {
        major: atoi(tag_value(ver, "MAJOR")),
        minor: atoi(tag_value(ver, "MINOR")),
        build: atoi(tag_value(ver, "BUILD")),
        revision: atoi(tag_value(ver, "SPBUILD")),
    };
    if v.major <= 5 {
        v.major = 0;
        v.minor = 0;
    } else if v.major == 6 {
        match v.minor {
            0 => v.major = 0,
            1 => {
                v.major = 7;
                v.minor = 0;
            }
            2 => {
                v.major = 8;
                v.minor = 0;
            }
            3 => {
                v.major = 8;
                v.minor = 1;
            }
            4 => {
                v.major = 10;
                v.minor = 0;
            }
            _ => {}
        }
    } else if v.major == 10 && v.build > 20000 {
        v.major = 11;
    }
    v
}

/// Rufus `img_report` arch for `CreateUnattendXml` (Rufus
/// `rufus.c`: `arch = _log2(img_report.has_efi >> 1)`): from the WIM
/// XML `<WINDOWS><ARCH>` — the `PROCESSOR_ARCHITECTURE` value
/// (`9` = AMD64, `12` = ARM64, `0` = x86). The port's
/// [`UnattendArch`] only models the two 64-bit targets, so anything
/// else falls back to AMD64.
pub fn parse_arch_from_wim_xml(xml: &str, index: usize) -> UnattendArch {
    let arch = nth_image_block(xml, index)
        .and_then(|b| nested_tag_value(b, "WINDOWS", "ARCH"))
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(9);
    if arch == 12 {
        UnattendArch::Arm64
    } else {
        UnattendArch::Amd64
    }
}

/// One WIM image edition (Rufus `GetEditions`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WimEdition {
    /// `INDEX` attribute of the `<IMAGE>` element (1-based).
    pub index: u32,
    /// `<DISPLAYNAME>`, falling back to `<DESCRIPTION>`, then
    /// `"Unknown Windows Version"` (Rufus `GetEditions`).
    pub display_name: String,
    /// `<NAME>` (e.g. `"Windows 11 Pro"`).
    pub name: String,
}

/// Rufus `GetEditions` (XML part only): list every `<IMAGE>` in the
/// WIM XML index with its display name. The interactive part (asking
/// the user which `install.wim` to use when there are several, and
/// matching the host edition) is [`match_host_edition`].
pub fn parse_editions_from_wim_xml(xml: &str) -> Vec<WimEdition> {
    let mut out = Vec::new();
    let mut n = 0usize;
    while let Some(block) = nth_image_block(xml, n) {
        // INDEX attribute lives on the opening <IMAGE ...> tag.
        let mut search_from = 0usize;
        let mut index = (n + 1) as u32;
        // Find the n-th <IMAGE tag and read its INDEX="…" attribute.
        {
            let mut pos = 0usize;
            for _ in 0..=n {
                let open = xml[pos..].find("<IMAGE").map(|i| i + pos);
                let Some(o) = open else { break };
                let end = xml[o..].find('>').map(|i| i + o);
                let Some(e) = end else { break };
                if let Some(attr) = xml[o..e].find("INDEX=\"") {
                    let vstart = o + attr + 7;
                    if let Some(vend) = xml[vstart..].find('"') {
                        index = xml[vstart..vstart + vend].parse().unwrap_or(index);
                    }
                }
                pos = e + 1;
                search_from = pos;
            }
            let _ = search_from;
        }
        let display = tag_value(block, "DISPLAYNAME")
            .or_else(|| tag_value(block, "DESCRIPTION"))
            .unwrap_or("Unknown Windows Version")
            .to_string();
        let name = tag_value(block, "NAME").unwrap_or("").to_string();
        out.push(WimEdition {
            index,
            display_name: display,
            name,
        });
        n += 1;
    }
    out
}

/// Rufus `GetEditions` host-edition match: the edition whose `<NAME>`
/// ends with the host edition suffix (e.g. `"Pro"`) is the default
/// `unattend_edition_index` (0-based position in `editions`).
/// Returns `None` when nothing matches (Rufus then keeps index 0).
pub fn match_host_edition(editions: &[WimEdition], host_edition_suffix: &str) -> Option<usize> {
    if host_edition_suffix.is_empty() {
        return None;
    }
    editions.iter().position(|e| {
        e.name.len() > host_edition_suffix.len()
            && e.name
                .to_ascii_lowercase()
                .ends_with(&host_edition_suffix.to_ascii_lowercase())
    })
}

/// Rufus `GetUILanguage` (XML part only): the `<LANGUAGE>` of
/// `IMAGE[1]/WINDOWS/LANGUAGES` in `sources/boot.wim`'s XML index,
/// defaulting to `"en-US"` when anything is missing.
pub fn ui_language_from_wim_xml(xml: &str) -> String {
    nth_image_block(xml, 1)
        .and_then(|b| nested_tag_value(b, "LANGUAGES", "LANGUAGE"))
        .map(|s| s.to_string())
        .unwrap_or_else(|| "en-US".to_string())
}

// ---------------------------------------------------------------------------
// WinPE setup — Rufus `SetupWinPE` (wue.c): pure parts.
// ---------------------------------------------------------------------------

/// Which WinPE flavour an image carries (`img_report.winpe` bits).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WinPeKind {
    pub amd64: bool,
    pub minint: bool,
    pub uses_minint: bool,
}

/// Rufus `SetupWinPE` base-directory choice: `basedir[2 * (index / 2)]`
/// for `ntdetect.com` / `setupldr.bin`, `basedir[index]` for
/// `txtsetup.sif`, where `index` is 1 for AMD64 WinPE, 2 for `\minint`,
/// 0 otherwise.
pub fn winpe_basedir(kind: WinPeKind) -> (&'static str, &'static str) {
    let index = if kind.amd64 {
        1
    } else if kind.minint {
        2
    } else {
        0
    };
    let basedir = ["i386", "amd64", "minint"];
    // basedir[2 * (index / 2)] for the loader files, basedir[index] for sif.
    (basedir[2 * (index / 2)], basedir[index])
}

/// Rufus `SetupWinPE` plan for a drive letter, as pure data (no file
/// I/O): the files Rufus copies and the `txtsetup.sif` line it inserts
/// (`SetupSourceDevice = "\device\harddisk1\partition1"`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WinPePlan {
    pub ntdetect_src_dir: &'static str,
    pub txtsetup_src_dir: &'static str,
    pub setupldr_src_dir: &'static str,
    /// `None` when the image uses `\minint` with the `/minint` option
    /// (Rufus: "nothing to patch").
    pub patch_setupldr: bool,
    pub insert_setup_source_device: bool,
}

/// Build the WinPE setup plan for a drive: loader/SIF directories and whether `setupldr.bin` needs patching.
pub fn winpe_plan(drive_letter: char, kind: WinPeKind) -> WinPePlan {
    let _ = drive_letter;
    let (loader_dir, sif_dir) = winpe_basedir(kind);
    WinPePlan {
        ntdetect_src_dir: loader_dir,
        txtsetup_src_dir: sif_dir,
        setupldr_src_dir: loader_dir,
        patch_setupldr: !(kind.minint && kind.uses_minint),
        insert_setup_source_device: !kind.uses_minint,
    }
}

/// Rufus `iso.c` WinPE detection (`img_report.winpe` bits): the
/// extracted tree (here: the target drive root — Rufus reads the
/// files off the target after `ExtractISO`) holds the XP-era loader
/// files `ntdetect.com` / `setupldr.bin` / `txtsetup.sif` under
/// `i386`, `amd64` or `minint`. The masks are Rufus' (`WINPE_I386`:
/// all three files in `i386`; `WINPE_AMD64`: `ntdetect.com` +
/// `setupldr.bin` in `i386` and `txtsetup.sif` in `amd64` — the AMD64
/// loader files live in `i386`, the quirk [`winpe_plan`] encodes;
/// `WINPE_MININT`: all three files in `minint`).
/// Returns `None` when the tree is not a WinPE image.
/// `uses_minint` comes from `txtsetup.sif`'s `OsLoadOptions`
/// containing `/minint` (Rufus `iso.c` WinPE 1.x scan).
pub fn detect_winpe_kind(root: &std::path::Path) -> Option<WinPeKind> {
    let has = |dir: &str, name: &str| root.join(dir).join(name).is_file();
    let i386_loaders = has("i386", "ntdetect.com") && has("i386", "setupldr.bin");
    let amd64 = i386_loaders && has("amd64", "txtsetup.sif");
    let minint = has("minint", "ntdetect.com")
        && has("minint", "setupldr.bin")
        && has("minint", "txtsetup.sif");
    let i386 = i386_loaders && has("i386", "txtsetup.sif");
    if !amd64 && !minint && !i386 {
        return None;
    }
    let mut kind = WinPeKind {
        amd64,
        minint,
        uses_minint: false,
    };
    let (_, sif_dir) = winpe_basedir(kind);
    kind.uses_minint = txtsetup_uses_minint(root, sif_dir);
    Some(kind)
}

/// `OsLoadOptions` in `txtsetup.sif` contains `/minint` (Rufus
/// `iso.c`: `img_report.uses_minint`).
fn txtsetup_uses_minint(root: &std::path::Path, sif_dir: &str) -> bool {
    let Ok(text) = std::fs::read_to_string(root.join(sif_dir).join("txtsetup.sif")) else {
        return false;
    };
    let lower = text.to_ascii_lowercase();
    let Some(pos) = lower.find("osloadoptions") else {
        return false;
    };
    lower[pos..]
        .lines()
        .next()
        .is_some_and(|line| line.contains("/minint"))
}

/// Rufus `SetupWinPE` CRC patch: in `setupldr.bin`, bytes `0x2060..0x2062`
/// `0x74 0x03` (Win2k3 CRC check) become `0xEB 0x1A`. Returns `true`
/// when the patch was applied.
pub fn patch_setupldr_crc(data: &mut [u8]) -> bool {
    if data.len() > 0x2061 && data[0x2060] == 0x74 && data[0x2061] == 0x03 {
        data[0x2060] = 0xEB;
        data[0x2061] = 0x1A;
        true
    } else {
        false
    }
}

/// Rufus `SetupWinPE` disk masquerading: the first `rdisk(0)` becomes
/// `rdisk(1)`. Returns `true` when patched.
pub fn patch_rdisk_zero(data: &mut [u8]) -> bool {
    let needle = b"rdisk(0)";
    if data.len() < needle.len() {
        return false;
    }
    for i in 0..=(data.len() - needle.len()) {
        if &data[i..i + needle.len()] == needle {
            data[i + 6] = b'1';
            return true;
        }
    }
    false
}

/// Byte-level `strcpy` replacement as Rufus does it in `SetupWinPE`:
/// find `from` in `data` and overwrite it with `to` (padded with NULs
/// to the length of `from`, like `strcpy` into a fixed buffer leaves
/// the tail). Returns the byte offset patched, or `None`.
/// Rufus uses this for `\minint\...` → `\i386\...` / `\amd64\...`
/// and `$win_nt$.~bt` → `i386` / `amd64`.
pub fn replace_path_in_image(data: &mut [u8], from: &[u8], to: &[u8]) -> Option<usize> {
    if from.is_empty() || data.len() < from.len() || to.len() > from.len() {
        return None;
    }
    for i in 0..=(data.len() - from.len()) {
        if &data[i..i + from.len()] == from {
            data[i..i + to.len()].copy_from_slice(to);
            for b in &mut data[i + to.len()..i + from.len()] {
                *b = 0;
            }
            return Some(i);
        }
    }
    None
}

/// Rufus `SetupWinPE` `[SetupData]` insertion: `txtsetup.sif` gains
/// `SetupSourceDevice = "\device\harddisk1\partition1"` right after the
/// `[SetupData]` header (Rufus inserts the line into the section); when
/// there is no `[SetupData]` section one is appended. The file's line
/// endings (CRLF or LF) are preserved.
pub fn insert_setup_source_device(text: &str) -> String {
    const LINE: &str = "SetupSourceDevice = \"\\device\\harddisk1\\partition1\"";
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out: Vec<&str> = Vec::new();
    let mut inserted = false;
    for line in text.split('\n') {
        // Normalise CRLF line endings: the `\r` is re-added by the
        // join below, so a `[SetupData]` line never gains a double
        // `\r` before the inserted line.
        let trimmed = line.trim_end_matches('\r');
        out.push(trimmed);
        if !inserted && trimmed.trim() == "[SetupData]" {
            out.push(LINE);
            inserted = true;
        }
    }
    if !inserted {
        if !out.is_empty() && !out.last().unwrap().is_empty() {
            out.push("");
        }
        out.push("[SetupData]");
        out.push(LINE);
    }
    out.join(eol)
}

/// Read the embedded XML document out of a WIM file's bytes
/// (`MS-WIM` header, 208 bytes; the XML resource header
/// `rhXmlData` sits at offset 72 as a 24-byte `RESHDR_DISK_SHORT`:
/// `liOriginalSize` (u64), `liSize` (u64), `liOffset` (u64)).
///
/// The XML is stored uncompressed as UTF-16LE. When the header is
/// missing or corrupt the first 1 MiB is scanned for a UTF-16LE
/// `<WIM` … `</WIM>` document instead, so ESD-ish or truncated
/// images still yield their XML when it is present.
pub fn read_wim_xml(data: &[u8]) -> Option<String> {
    fn u64le(b: &[u8], at: usize) -> u64 {
        let mut v = 0u64;
        for (i, byte) in b[at..at + 8].iter().enumerate() {
            v |= (*byte as u64) << (8 * i);
        }
        v
    }
    fn utf16le(bytes: &[u8]) -> Option<String> {
        if !bytes.len().is_multiple_of(2) {
            return None;
        }
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let text = String::from_utf16(&units).ok()?;
        if text.contains("<WIM") {
            Some(text)
        } else {
            None
        }
    }
    if data.len() >= 208 && &data[..8] == b"MSWIM\0\0\0" {
        let size = u64le(data, 80) as usize;
        let offset = u64le(data, 88) as usize;
        if size > 0 && offset > 0 && offset.checked_add(size).is_some_and(|e| e <= data.len()) {
            if let Some(xml) = utf16le(&data[offset..offset + size]) {
                return Some(xml);
            }
        }
    }
    // Fallback scan: UTF-16LE `<WIM` ... `</WIM>` (the document may
    // start with `<?xml ...?>` or directly with `<WIM>`).
    let start_needle: [u8; 8] = [0x3C, 0, 0x57, 0, 0x49, 0, 0x4D, 0];
    let end_needle: [u8; 12] = [0x3C, 0, 0x2F, 0, 0x57, 0, 0x49, 0, 0x4D, 0, 0x3E, 0];
    let window = data.len().min(1024 * 1024);
    let hay = &data[..window];
    let mut start = None;
    for i in 0..=hay.len().saturating_sub(start_needle.len()) {
        if hay[i..i + start_needle.len()] == start_needle {
            start = Some(i);
            break;
        }
    }
    let start = start?;
    for i in start..=hay.len().saturating_sub(end_needle.len()) {
        if hay[i..i + end_needle.len()] == end_needle {
            return utf16le(&hay[start..i + end_needle.len()]);
        }
    }
    None
}

/// Read the embedded XML document out of a WIM/ESD file on disk
/// (pure `std::fs` I/O — testable on any host).
pub fn read_wim_xml_file(path: &std::path::Path) -> std::io::Result<Option<String>> {
    let data = std::fs::read(path)?;
    Ok(read_wim_xml(&data))
}

// ---------------------------------------------------------------------------
// Stubs — need wimlib / the live target drive / DISM, not Win32 APIs.
// ---------------------------------------------------------------------------

/// Local error type for the `#[cfg(windows)]` stubs (see `darkmode_ext.rs`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(windows)]
pub enum WueError {
    Unsupported(&'static str),
    Win32(u32),
}

#[cfg(windows)]
impl std::fmt::Display for WueError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WueError::Unsupported(what) => write!(f, "unsupported: {what}"),
            WueError::Win32(code) => write!(f, "Win32 error {code}"),
        }
    }
}

#[cfg(windows)]
impl std::error::Error for WueError {}

#[cfg(windows)]
mod win32_impl {
    use super::*;
    use crate::dialogs::show_selection;
    use crate::dialogs_ext::{
        notify_ok, run_command, selection_single_index, DialogsExtError, SelectionChoice,
        SelectionOptions,
    };
    use crate::i18n::{t, Lang};
    use crate::theme::Theme;
    use std::ffi::c_void;
    use std::path::{Path, PathBuf};
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, BOOL, HANDLE, HWND};
    use windows::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyW, RegLoadKeyW, RegSetValueExW, RegUnLoadKeyW, HKEY,
        HKEY_LOCAL_MACHINE, REG_DWORD,
    };
    use windows::Win32::System::Threading::GetCurrentProcess;

    use crate::dism::{
        dism_apply_image, dism_available, dism_close_session, dism_initialize, dism_mount_image,
        dism_open_session, dism_shutdown, dism_unmount_image, DismProgress,
        DISM_UNAVAILABLE_MESSAGE,
    };

    // `advapi32.dll` privilege helpers — the `windows` 0.58 imports
    // are gated behind `Win32_Security` (not enabled here).
    #[link(name = "advapi32")]
    extern "system" {
        fn OpenProcessToken(
            process_handle: HANDLE,
            desired_access: u32,
            token_handle: *mut HANDLE,
        ) -> BOOL;
        fn LookupPrivilegeValueW(system_name: PCWSTR, name: PCWSTR, luid: *mut Luid) -> BOOL;
        fn AdjustTokenPrivileges(
            token_handle: HANDLE,
            disable_all_privileges: BOOL,
            new_state: *const TokenPrivileges,
            buffer_length: u32,
            previous_state: *mut c_void,
            return_length: *mut u32,
        ) -> BOOL;
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Luid {
        low_part: u32,
        high_part: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct LuidAndAttributes {
        luid: Luid,
        attributes: u32,
    }

    #[repr(C)]
    struct TokenPrivileges {
        privilege_count: u32,
        privileges: [LuidAndAttributes; 1],
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn pcw(s: &[u16]) -> PCWSTR {
        PCWSTR(s.as_ptr())
    }

    fn io_err(e: std::io::Error) -> WueError {
        WueError::Win32(e.raw_os_error().unwrap_or(0) as u32)
    }

    /// Read the embedded XML out of a WIM/ESD file (pure reader in
    /// [`read_wim_xml_file`]); `None` XML becomes an error.
    fn wim_xml(wim_path: &str) -> Result<String, WueError> {
        match read_wim_xml_file(Path::new(wim_path)) {
            Ok(Some(xml)) => Ok(xml),
            Ok(None) => Err(WueError::Unsupported(
                "no WIM XML document found in the image file",
            )),
            Err(e) => Err(io_err(e)),
        }
    }

    /// Rufus `PopulateWindowsVersion` — the XML document is read
    /// straight out of the WIM file with the pure reader
    /// [`read_wim_xml`] (no `wimlib` needed); the version half is
    /// [`parse_win_version_from_wim_xml`]. `index` is the 0-based
    /// image index.
    pub fn populate_windows_version(wim_path: &str, index: usize) -> Result<WinVersion, WueError> {
        Ok(parse_win_version_from_wim_xml(&wim_xml(wim_path)?, index))
    }

    /// Rufus `CreateUnattendXml` arch for this image: the WIM XML
    /// `<ARCH>` of image `index` ([`parse_arch_from_wim_xml`]).
    /// The Win-To-Go write path uses this for `UnattendOptions.arch`
    /// (an ARM64 image gets `arm64` unattend XML, not `amd64`).
    pub fn unattend_arch_from_wim(wim_path: &str, index: usize) -> Result<UnattendArch, WueError> {
        Ok(parse_arch_from_wim_xml(&wim_xml(wim_path)?, index))
    }

    /// `sources\boot.wim` next to `sources\install.wim` / `.esd`
    /// (Rufus `GetUILanguage` reads `image_path + "|sources/boot.wim"`).
    pub fn boot_wim_path_for(wim_path: &str) -> String {
        std::path::Path::new(wim_path)
            .with_file_name("boot.wim")
            .to_string_lossy()
            .into_owned()
    }

    /// Rufus `GetEditions` — editions come from the WIM's own XML
    /// (`DISPLAYNAME`, falling back to `DESCRIPTION`, then
    /// `"Unknown Windows Version"`), parsed by
    /// [`parse_editions_from_wim_xml`].
    pub fn get_editions(wim_path: &str) -> Result<Vec<WimEdition>, WueError> {
        Ok(parse_editions_from_wim_xml(&wim_xml(wim_path)?))
    }

    /// Rufus `GetUILanguage` — the UI language of `boot.wim`'s
    /// second image (Rufus reads image 2), parsed by
    /// [`ui_language_from_wim_xml`]; `"en-US"` when absent.
    pub fn get_ui_language(boot_wim_path: &str) -> Result<String, WueError> {
        Ok(ui_language_from_wim_xml(&wim_xml(boot_wim_path)?))
    }

    /// Rufus `SetWinToGoIndex` — asks the user which WIM edition to
    /// apply (selection dialog with the edition names, pre-selected
    /// to the host edition when it matches). Returns the 1-based
    /// WIM image index, `-2` on cancel, `-1` on error.
    ///
    /// Build notices from `wue.c` are kept: images older than
    /// build 15000 get the removable-GPT warning, build 17763 gets
    /// the `WppRecorder` notice (both informational — the dialog
    /// still opens, since the drive layout is not known here).
    pub fn set_win_to_go_index(
        parent: HWND,
        theme: &Theme,
        lang: Lang,
        wim_path: &str,
        host_suffix: &str,
    ) -> i32 {
        let editions = match get_editions(wim_path) {
            Ok(e) if !e.is_empty() => e,
            _ => return -1,
        };
        if editions.len() == 1 {
            return editions[0].index as i32;
        }
        let version = populate_windows_version(wim_path, 0).unwrap_or_default();
        if version.build != 0 && version.build < 15000 {
            notify_ok(parent, lang, "warning_title", t(lang, "wintogo_old_build"));
        }
        if version.build == 17763 {
            notify_ok(parent, lang, "warning_title", t(lang, "wintogo_wpp_notice"));
        }
        let default = match_host_edition(&editions, host_suffix).unwrap_or(0);
        // What the user is picking from: the version + architecture
        // of the image and its UI language (Rufus `GetUILanguage`
        // reads `boot.wim`; the Win-To-Go write path feeds the same
        // language into `UnattendOptions.ui_language`).
        let arch = unattend_arch_from_wim(wim_path, 0).unwrap_or(UnattendArch::Amd64);
        let mut detail = String::new();
        if version.build != 0 {
            detail = format!("{} ({})", version.display_name(), arch.xml_name());
        }
        if let Ok(ui_lang) = get_ui_language(&boot_wim_path_for(wim_path)) {
            if !detail.is_empty() {
                detail.push_str(" — ");
            }
            detail.push_str(&format!("UI: {ui_lang}"));
        }
        let message = if detail.is_empty() {
            t(lang, "edition_label").to_string()
        } else {
            format!("{} — {detail}", t(lang, "edition_label"))
        };
        let opts = SelectionOptions {
            title: t(lang, "selection_title").to_string(),
            message,
            choices: editions
                .iter()
                .map(|e| SelectionChoice {
                    label: e.display_name.clone(),
                    enabled: true,
                })
                .collect(),
            multi_select: false,
            default_selected: vec![default],
            show_username: false,
            username: String::new(),
            show_editions: false,
            editions: Vec::new(),
            edition_selected: 0,
            icon_warning: false,
        };
        let result = show_selection(parent, theme, lang, &opts);
        if result.cancelled {
            return -2;
        }
        let idx = selection_single_index(result.mask);
        if idx < 0 || (idx as usize) >= editions.len() {
            return -1;
        }
        editions[idx as usize].index as i32
    }

    /// Rufus `FormatThread` (ISO flow) WinPE step, standalone: when
    /// the extracted tree on `target_root` carries WinPE loader files
    /// ([`detect_winpe_kind`]), run [`setup_winpe`] (copy + patch
    /// the loader) and return `true`; `false` when the image is not
    /// WinPE (nothing to do). The ISO-mode patch calls this right
    /// after extraction on a BIOS target;
    /// [`apply_windows_customization`] also runs it for BIOS targets
    /// (see `UNATTEND_BIOS_TARGET`).
    pub fn apply_winpe_fixup(drive_letter: char, target_root: &Path) -> Result<bool, WueError> {
        match detect_winpe_kind(target_root) {
            Some(kind) => {
                setup_winpe(drive_letter, target_root, kind)?;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    /// Rufus `SetupWinPE` — copies `ntdetect.com` / `txtsetup.sif` /
    /// `setupldr.bin` (renamed to `BOOTMGR`) from `source_dir`
    /// (the mounted/extracted ISO) onto the target drive and
    /// patches the loader: `[SetupData] SetupSourceDevice` is
    /// inserted into `txtsetup.sif`, the `setupldr.bin` CRC check
    /// is patched out, `\minint\` and `$win_nt$.~bt` are
    /// rewritten to the image's base directory and the first
    /// `rdisk(0)` becomes `rdisk(1)`. Pure plan and patches:
    /// [`winpe_plan`], [`patch_setupldr_crc`],
    /// [`patch_rdisk_zero`], [`replace_path_in_image`].
    pub fn setup_winpe(
        drive_letter: char,
        source_dir: &Path,
        kind: WinPeKind,
    ) -> Result<(), WueError> {
        let plan = winpe_plan(drive_letter, kind);
        let root = PathBuf::from(format!("{drive_letter}:\\"));
        let copy = |src_dir: &str, name: &str, dest: &str| -> Result<(), WueError> {
            let src = source_dir.join(src_dir).join(name);
            let dst = root.join(dest);
            std::fs::copy(&src, &dst).map_err(io_err)?;
            Ok(())
        };
        copy(plan.ntdetect_src_dir, "ntdetect.com", "ntdetect.com")?;
        copy(plan.txtsetup_src_dir, "txtsetup.sif", "txtsetup.sif")?;
        copy(plan.setupldr_src_dir, "setupldr.bin", "BOOTMGR")?;
        if plan.insert_setup_source_device {
            let sif = root.join("txtsetup.sif");
            let text = std::fs::read_to_string(&sif).map_err(io_err)?;
            std::fs::write(&sif, insert_setup_source_device(&text)).map_err(io_err)?;
        }
        if plan.patch_setupldr {
            let bootmgr = root.join("BOOTMGR");
            let mut data = std::fs::read(&bootmgr).map_err(io_err)?;
            let (_, sif_dir) = winpe_basedir(kind);
            let _ = patch_setupldr_crc(&mut data);
            let target = format!("\\{sif_dir}\\");
            let _ = replace_path_in_image(&mut data, b"\\minint\\", target.as_bytes());
            let _ = patch_rdisk_zero(&mut data);
            let _ = replace_path_in_image(&mut data, b"$win_nt$.~bt", sif_dir.as_bytes());
            std::fs::write(&bootmgr, &data).map_err(io_err)?;
        }
        Ok(())
    }

    /// Rufus `SetupWinToGo` — applies the WIM image to the target
    /// drive with DISM (`DismApplyImage`, image `image_index`),
    /// then, when an ESP drive letter is given, formats it FAT32
    /// (`format.com /FS:FAT32 /Q /Y`), installs the boot files
    /// with `bcdboot /f ALL` and disables boot recovery
    /// (`bcdedit recoveryenabled no`). Writes a real disk — the
    /// caller runs this only after the user's Start confirmation.
    pub fn setup_win_to_go(
        drive_letter: char,
        wim_path: &str,
        image_index: u32,
        esp_drive_letter: Option<char>,
    ) -> Result<(), WueError> {
        // DISM is runtime-loaded (crate::dism): without it the loader
        // used to kill the process at startup ("Entry Point Not
        // Found / DismApplyImage"). Fail here with a clear message
        // instead — the main DD-write path never needs DISM.
        if !dism_available() {
            return Err(WueError::Unsupported(DISM_UNAVAILABLE_MESSAGE));
        }
        let wim = wide(wim_path);
        let target = wide(&format!("{drive_letter}:\\"));
        unsafe {
            let hr = dism_initialize(0, PCWSTR::null(), PCWSTR::null());
            if hr.is_err() {
                return Err(WueError::Win32(hr.0 as u32));
            }
            let mut session: usize = 0;
            let hr = dism_open_session(pcw(&wim), image_index, PCWSTR::null(), &mut session);
            if hr.is_err() {
                let _ = dism_shutdown();
                return Err(WueError::Win32(hr.0 as u32));
            }
            let hr = dism_apply_image(
                session,
                pcw(&target),
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            let _ = dism_close_session(session);
            let _ = dism_shutdown();
            if hr.is_err() {
                return Err(WueError::Win32(hr.0 as u32));
            }
        }
        if let Some(esp) = esp_drive_letter {
            let run = |cmd: &str| -> Result<(), WueError> {
                let code = run_command(cmd).map_err(|e| match e {
                    DialogsExtError::Win32(c) => WueError::Win32(c),
                    _ => WueError::Unsupported("command failed to start"),
                })?;
                if code != 0 {
                    return Err(WueError::Win32(code as u32));
                }
                Ok(())
            };
            run(&format!(
                "C:\\Windows\\System32\\format.com {esp}: /FS:FAT32 /Q /Y"
            ))?;
            run(&format!(
                "C:\\Windows\\System32\\bcdboot.exe {drive_letter}:\\Windows /s {esp}: /f ALL"
            ))?;
            run(&format!(
                "C:\\Windows\\System32\\bcdedit.exe /store {esp}:\\EFI\\Microsoft\\Boot\\BCD /set {{default}} recoveryenabled no"
            ))?;
        }
        Ok(())
    }

    /// Enable `SeBackupPrivilege` + `SeRestorePrivilege` on the
    /// current process token (needed by `RegLoadKeyW`).
    fn enable_backup_restore_privileges() {
        unsafe {
            let mut token = HANDLE::default();
            // TOKEN_ADJUST_PRIVILEGES (0x20) | TOKEN_QUERY (0x08).
            if !OpenProcessToken(GetCurrentProcess(), 0x20 | 0x08, &mut token).as_bool() {
                return;
            }
            for name in ["SeBackupPrivilege", "SeRestorePrivilege"] {
                let name_w = wide(name);
                let mut luid = Luid {
                    low_part: 0,
                    high_part: 0,
                };
                if LookupPrivilegeValueW(PCWSTR::null(), pcw(&name_w), &mut luid).as_bool() {
                    // SE_PRIVILEGE_ENABLED = 2.
                    let tp = TokenPrivileges {
                        privilege_count: 1,
                        privileges: [LuidAndAttributes {
                            luid,
                            attributes: 2,
                        }],
                    };
                    let _ = AdjustTokenPrivileges(
                        token,
                        BOOL(0),
                        &tp,
                        0,
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                    );
                }
            }
            let _ = CloseHandle(token);
        }
    }

    /// Rufus `ApplyWindowsCustomization` offline-registry half:
    /// load the target's `SYSTEM` hive as `RUFUS_OFFLINE_HIVE` and
    /// write the `LabConfig` bypass keys (`BypassTPMCheck`,
    /// `BypassSecureBootCheck`, `BypassRAMCheck` = 1) under
    /// `ControlSet001\Control\LabConfig`, then unload the hive.
    fn apply_labconfig_bypass(root: &Path) -> Result<(), WueError> {
        enable_backup_restore_privileges();
        let hive = root
            .join("Windows")
            .join("System32")
            .join("config")
            .join("SYSTEM");
        let hive_w = wide(&hive.to_string_lossy());
        let key_w = wide("RUFUS_OFFLINE_HIVE");
        unsafe {
            let err = RegLoadKeyW(HKEY_LOCAL_MACHINE, pcw(&key_w), pcw(&hive_w));
            if err.0 != 0 {
                return Err(WueError::Win32(err.0));
            }
            let result = (|| -> Result<(), WueError> {
                let sub = wide("RUFUS_OFFLINE_HIVE\\ControlSet001\\Control\\LabConfig");
                let mut hkey = HKEY::default();
                // `RegCreateKeyExW` is gated behind `Win32_Security`
                // (not enabled); `RegCreateKeyW` is the same call
                // with non-volatile + full access.
                let err = RegCreateKeyW(HKEY_LOCAL_MACHINE, pcw(&sub), &mut hkey);
                if err.0 != 0 {
                    return Err(WueError::Win32(err.0));
                }
                for name in ["BypassTPMCheck", "BypassSecureBootCheck", "BypassRAMCheck"] {
                    let n = wide(name);
                    let err =
                        RegSetValueExW(hkey, pcw(&n), 0, REG_DWORD, Some(&1u32.to_le_bytes()));
                    if err.0 != 0 {
                        let _ = RegCloseKey(hkey);
                        return Err(WueError::Win32(err.0));
                    }
                }
                let _ = RegCloseKey(hkey);
                Ok(())
            })();
            let _ = RegUnLoadKeyW(HKEY_LOCAL_MACHINE, pcw(&key_w));
            result
        }
    }

    /// Mount `boot_wim` image index 2 read-write, write the
    /// unattend file to `sources\$OEM$\$\Panther\unattend.xml`
    /// inside it and unmount with commit (Rufus `wue.c`:
    /// `ApplyWindowsCustomization` boot.wim update — the `wimlib`
    /// half replaced by DISM, which is the Windows-native API for
    /// the same operation).
    fn inject_unattend_into_boot_wim(boot_wim: &str, unattend_xml: &str) -> Result<(), WueError> {
        // Same DISM availability gate as setup_win_to_go (see above).
        if !dism_available() {
            return Err(WueError::Unsupported(DISM_UNAVAILABLE_MESSAGE));
        }
        let mount = std::env::temp_dir().join("KalaBoot").join("bootwim_mount");
        std::fs::create_dir_all(&mount).map_err(io_err)?;
        let wim = wide(boot_wim);
        let mnt = wide(&mount.to_string_lossy());
        unsafe {
            let hr = dism_initialize(0, PCWSTR::null(), PCWSTR::null());
            if hr.is_err() {
                return Err(WueError::Win32(hr.0 as u32));
            }
            // DISM_MOUNT_READWRITE = 1.
            let hr = dism_mount_image(
                pcw(&wim),
                pcw(&mnt),
                2,
                PCWSTR::null(),
                1,
                DismProgress {
                    progress_callback: std::ptr::null_mut(),
                    cancel: std::ptr::null_mut(),
                    progress_data: std::ptr::null_mut(),
                },
            );
            if hr.is_err() {
                let _ = dism_shutdown();
                return Err(WueError::Win32(hr.0 as u32));
            }
            let panther = mount
                .join("sources")
                .join("$OEM$")
                .join("$")
                .join("Panther");
            let write = std::fs::create_dir_all(&panther)
                .and_then(|_| std::fs::copy(unattend_xml, panther.join("unattend.xml")));
            let commit = BOOL(if write.is_ok() { 1 } else { 0 });
            let hr2 = dism_unmount_image(
                pcw(&mnt),
                commit,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            let _ = dism_shutdown();
            if let Err(e) = write {
                return Err(io_err(e));
            }
            if hr2.is_err() {
                return Err(WueError::Win32(hr2.0 as u32));
            }
        }
        Ok(())
    }

    /// Rufus `ApplyWindowsCustomization` — applies the WUE
    /// `unattend.xml` customizations to the applied image:
    ///
    /// * Windows To Go (`UNATTEND_WINDOWS_TO_GO`): the unattend
    ///   file goes to `Windows\Panther\unattend.xml` only.
    /// * Standard install: `sources\appraiserres.dll` is backed
    ///   up to `.bak` and replaced by a zero-byte placeholder
    ///   (setup then fails to load it and skips the hardware
    ///   appraisal checks); the `setup.exe` wrapper is written
    ///   over `setup.exe` (original kept as `setup.exe.orig`)
    ///   only when the caller supplies the wrapper blob; the
    ///   `LabConfig` bypass keys are written into the offline
    ///   `SYSTEM` hive; the unattend file is copied to
    ///   `sources\$OEM$\$\Panther\unattend.xml`; and, when
    ///   `boot_wim_path` is given and the flags ask for it, the
    ///   unattend file is injected into `boot.wim` image 2.
    pub fn apply_windows_customization(
        drive_letter: char,
        flags: u32,
        unattend_xml_path: Option<&str>,
        setup_wrapper: Option<&[u8]>,
        boot_wim_path: Option<&str>,
    ) -> Result<(), WueError> {
        let root = PathBuf::from(format!("{drive_letter}:\\"));
        if flags & UNATTEND_WINDOWS_TO_GO != 0 {
            if let Some(xml) = unattend_xml_path {
                let panther = root.join("Windows").join("Panther");
                std::fs::create_dir_all(&panther).map_err(io_err)?;
                std::fs::copy(xml, panther.join("unattend.xml")).map_err(io_err)?;
            }
            return Ok(());
        }
        if flags & UNATTEND_BIOS_TARGET != 0 {
            // Rufus `FormatThread` order: on a BIOS target the WinPE
            // fixup runs before the customizations below. The
            // extracted ISO tree already sits on the target drive, so
            // the fixup reads the loader files off the target root
            // itself. (A failed fixup fails the write — Rufus sets
            // `ErrorStatus`, which fails the format the same way.)
            apply_winpe_fixup(drive_letter, &root)?;
        }
        let appraiser = root.join("sources").join("appraiserres.dll");
        if appraiser.exists() {
            let bak = root.join("sources").join("appraiserres.dll.bak");
            let _ = std::fs::remove_file(&bak);
            std::fs::rename(&appraiser, &bak).map_err(io_err)?;
            std::fs::write(&appraiser, []).map_err(io_err)?;
        }
        if let Some(blob) = setup_wrapper {
            let setup = root.join("setup.exe");
            if setup.exists() {
                let orig = root.join("setup.exe.orig");
                let _ = std::fs::remove_file(&orig);
                std::fs::rename(&setup, &orig).map_err(io_err)?;
            }
            std::fs::write(&setup, blob).map_err(io_err)?;
        }
        if flags & UNATTEND_WINPE_SETUP_MASK != 0 {
            apply_labconfig_bypass(&root)?;
        }
        if let Some(xml) = unattend_xml_path {
            let panther = root.join("sources").join("$OEM$").join("$").join("Panther");
            std::fs::create_dir_all(&panther).map_err(io_err)?;
            std::fs::copy(xml, panther.join("unattend.xml")).map_err(io_err)?;
        }
        if let (Some(boot_wim), Some(xml)) = (boot_wim_path, unattend_xml_path) {
            if flags & (UNATTEND_WINPE_SETUP_MASK | UNATTEND_USE_MS2023_BOOTLOADERS) != 0 {
                inject_unattend_into_boot_wim(boot_wim, xml)?;
            }
        }
        Ok(())
    }
}

#[cfg(windows)]
pub use win32_impl::*;

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_WIM_XML: &str = r#"<?xml version="1.0"?>
<WIM>
<IMAGE INDEX="1">
<NAME>Windows 11 Pro</NAME>
<DISPLAYNAME>Windows 11 Pro</DISPLAYNAME>
<DESCRIPTION>Windows 11 Pro Edition</DESCRIPTION>
<WINDOWS>
<VERSION><MAJOR>10</MAJOR><MINOR>0</MINOR><BUILD>22621</BUILD><SPBUILD>1</SPBUILD></VERSION>
<LANGUAGES><LANGUAGE>en-US</LANGUAGE></LANGUAGES>
</WINDOWS>
</IMAGE>
<IMAGE INDEX="2">
<NAME>Windows 11 Home</NAME>
<DESCRIPTION>Windows 11 Home Edition</DESCRIPTION>
<WINDOWS>
<VERSION><MAJOR>10</MAJOR><MINOR>0</MINOR><BUILD>22621</BUILD><SPBUILD>1</SPBUILD></VERSION>
</WINDOWS>
</IMAGE>
<IMAGE INDEX="3">
<NAME>Windows 7 Ultimate</NAME>
<DISPLAYNAME>Windows 7 Ultimate</DISPLAYNAME>
<WINDOWS>
<VERSION><MAJOR>6</MAJOR><MINOR>1</MINOR><BUILD>7601</BUILD><SPBUILD>0</SPBUILD></VERSION>
</WINDOWS>
</IMAGE>
</WIM>"#;

    #[test]
    fn flag_masks() {
        assert_eq!(UNATTEND_WINPE_SETUP_MASK, 0x801);
        assert_eq!(UNATTEND_SPECIALIZE_DEPLOYMENT_MASK, 0x1004);
        assert_eq!(UNATTEND_OOBE_MASK, 0x8E8);
        assert_eq!(UNATTEND_OFFLINE_SERVICING_MASK, 0x110);
        assert_eq!(UNATTEND_DEFAULT_SELECTION_MASK, 0x15);
        assert_eq!(UNATTEND_FULL_MASK, 0x1FFF);
        assert_eq!(UnattendArch::Amd64.xml_name(), "amd64");
        assert_eq!(UnattendArch::Arm64.index(), 4);
    }

    #[test]
    fn unattend_empty_flags_is_none() {
        let opts = UnattendOptions {
            flags: 0,
            ..Default::default()
        };
        assert_eq!(create_unattend_xml(&opts), None);
    }

    #[test]
    fn unattend_default_is_rufus_default_selection() {
        assert_eq!(
            UnattendOptions::default().flags,
            UNATTEND_DEFAULT_SELECTION_MASK
        );
        let xml = create_unattend_xml(&UnattendOptions::default()).unwrap();
        assert!(xml.contains("BypassTPMCheck"));
        assert!(xml.contains("BypassNRO"));
        assert!(xml.contains("<SanPolicy>4</SanPolicy>"));
    }

    #[test]
    fn unattend_pseudo_flags_are_masked_out() {
        // Pseudo-flags riding in the flags word (Win-To-Go, BIOS
        // target) must not change the XML, and alone they select no
        // section at all.
        let base = UnattendOptions {
            flags: UNATTEND_SECUREBOOT_TPM_MINRAM,
            ..Default::default()
        };
        let with_pseudo = UnattendOptions {
            flags: UNATTEND_SECUREBOOT_TPM_MINRAM | 0x10000 | 0x20000,
            ..Default::default()
        };
        assert_eq!(
            create_unattend_xml(&base),
            create_unattend_xml(&with_pseudo)
        );
        let only_pseudo = UnattendOptions {
            flags: 0x10000,
            ..Default::default()
        };
        assert_eq!(create_unattend_xml(&only_pseudo), None);
    }

    #[test]
    fn arch_from_wim_xml() {
        let xml = "<WIM><IMAGE INDEX=\"1\"><WINDOWS><ARCH>12</ARCH></WINDOWS></IMAGE><IMAGE INDEX=\"2\"><WINDOWS><ARCH>9</ARCH></WINDOWS></IMAGE></WIM>";
        assert_eq!(parse_arch_from_wim_xml(xml, 0), UnattendArch::Arm64);
        assert_eq!(parse_arch_from_wim_xml(xml, 1), UnattendArch::Amd64);
        // Missing image / missing ARCH -> AMD64 fallback.
        assert_eq!(parse_arch_from_wim_xml(xml, 9), UnattendArch::Amd64);
        assert_eq!(UnattendArch::Arm64.xml_name(), "arm64");
        assert_eq!(UnattendArch::Arm64.index(), 4);
        assert_eq!(UnattendArch::Amd64.xml_name(), "amd64");
    }

    #[test]
    fn detect_winpe_kind_rules() {
        let dir = std::env::temp_dir().join("kalaboot-winpe-detect-test");
        let _ = std::fs::remove_dir_all(&dir);
        let i386 = dir.join("i386");
        std::fs::create_dir_all(&i386).unwrap();
        // Empty tree -> not WinPE.
        assert_eq!(detect_winpe_kind(&dir), None);
        // i386 complete -> plain i386 kind, no /minint.
        for name in ["ntdetect.com", "setupldr.bin", "txtsetup.sif"] {
            std::fs::write(i386.join(name), b"x").unwrap();
        }
        assert_eq!(
            detect_winpe_kind(&dir),
            Some(WinPeKind {
                amd64: false,
                minint: false,
                uses_minint: false,
            })
        );
        // amd64 txtsetup.sif present too -> AMD64 kind (loaders stay
        // in i386, per the Rufus quirk).
        let amd64 = dir.join("amd64");
        std::fs::create_dir_all(&amd64).unwrap();
        std::fs::write(amd64.join("txtsetup.sif"), b"OsLoadOptions = \"\"").unwrap();
        assert_eq!(
            detect_winpe_kind(&dir),
            Some(WinPeKind {
                amd64: true,
                minint: false,
                uses_minint: false,
            })
        );
        // /minint in OsLoadOptions -> uses_minint.
        std::fs::write(
            amd64.join("txtsetup.sif"),
            b"[SetupData]\nOsLoadOptions = \"/noguiboot /minint\"\n",
        )
        .unwrap();
        assert!(detect_winpe_kind(&dir).unwrap().uses_minint);
        let _ = std::fs::remove_dir_all(&dir);

        // minint-only tree.
        let dir2 = std::env::temp_dir().join("kalaboot-winpe-detect-test2");
        let _ = std::fs::remove_dir_all(&dir2);
        let minint = dir2.join("minint");
        std::fs::create_dir_all(&minint).unwrap();
        for name in ["ntdetect.com", "setupldr.bin", "txtsetup.sif"] {
            std::fs::write(minint.join(name), b"x").unwrap();
        }
        assert_eq!(
            detect_winpe_kind(&dir2),
            Some(WinPeKind {
                amd64: false,
                minint: true,
                uses_minint: false,
            })
        );
        let _ = std::fs::remove_dir_all(&dir2);
    }

    #[test]
    fn unattend_bypass_only() {
        let opts = UnattendOptions {
            flags: UNATTEND_SECUREBOOT_TPM_MINRAM,
            ..Default::default()
        };
        let xml = create_unattend_xml(&opts).unwrap();
        assert!(xml.contains("<settings pass=\"windowsPE\">"));
        assert!(xml.contains("BypassTPMCheck"));
        assert!(xml.contains("BypassSecureBootCheck"));
        assert!(xml.contains("BypassRAMCheck"));
        assert!(xml.contains("<AcceptEula>true</AcceptEula>"));
        assert!(!xml.contains("oobeSystem"));
        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"utf-8\"?>"));
        assert!(xml.trim_end().ends_with("</unattend>"));
    }

    #[test]
    fn unattend_silent_install_disk_config() {
        let opts = UnattendOptions {
            flags: UNATTEND_SILENT_INSTALL,
            edition_index: 2,
            ..Default::default()
        };
        let xml = create_unattend_xml(&opts).unwrap();
        assert!(xml.contains("<DiskConfiguration>"));
        assert!(xml.contains("<Value>2</Value>"));
        assert!(xml.contains("<Label>RUFUS_BOOT</Label>"));
        assert!(xml.contains("<Size>260</Size>"));
        assert!(xml.contains("<UILanguage>en-US</UILanguage>"));
    }

    #[test]
    fn unattend_full_default_selection() {
        let opts = UnattendOptions {
            flags: UNATTEND_DEFAULT_SELECTION_MASK
                | UNATTEND_NO_DATA_COLLECTION
                | UNATTEND_SET_USER
                | UNATTEND_DUPLICATE_LOCALE
                | UNATTEND_QOL_ENHANCEMENTS
                | UNATTEND_DISABLE_BITLOCKER,
            username: "jubayer".to_string(),
            timezone_key: "Bangladesh Standard Time".to_string(),
            ..Default::default()
        };
        let xml = create_unattend_xml(&opts).unwrap();
        assert!(xml.contains("BypassNRO"));
        assert!(xml.contains("<ProtectYourPC>3</ProtectYourPC>"));
        assert!(xml.contains("<Name>jubayer</Name>"));
        assert!(xml.contains("<Value>UABhAHMAcwB3AG8AcgBkAA==</Value>"));
        assert!(xml.contains("<TimeZone>Bangladesh Standard Time</TimeZone>"));
        assert!(xml.contains("<SanPolicy>4</SanPolicy>"));
        assert!(xml.contains("<PreventDeviceEncryption>true</PreventDeviceEncryption>"));
        assert!(xml.contains("TurnOffWindowsCopilot"));
        assert!(xml.contains("net user \"jubayer\" /logonpasswordchg:yes"));
    }

    #[test]
    fn username_rules() {
        assert_eq!(
            sanitize_username("  jubayer  "),
            ("jubayer".to_string(), true)
        );
        assert_eq!(sanitize_username("a/b\\c:d"), ("a_b_c_d".to_string(), true));
        assert_eq!(sanitize_username("plain"), ("plain".to_string(), false));
        assert!(!is_allowed_account_name("Administrator"));
        assert!(!is_allowed_account_name("administrator"));
        assert!(!is_allowed_account_name(""));
        assert!(!is_allowed_account_name("   "));
        assert!(is_allowed_account_name("jubayer"));
        assert_eq!(validated_username("Guest"), None);
        assert_eq!(validated_username("jubayer"), Some("jubayer".to_string()));
        // `&` is an invalid username char, so "a&b" sanitizes to "a_b"
        // (Rufus filter_chars) before it ever reaches the document.
        let opts = UnattendOptions {
            flags: UNATTEND_SET_USER,
            username: "a&b".to_string(),
            ..Default::default()
        };
        let xml = create_unattend_xml(&opts).unwrap();
        assert!(xml.contains("<Name>a_b</Name>"));
    }

    #[test]
    fn win_version_adjustments() {
        let v = parse_win_version_from_wim_xml(SAMPLE_WIM_XML, 0);
        assert_eq!(
            v,
            WinVersion {
                major: 11,
                minor: 0,
                build: 22621,
                revision: 1
            }
        );
        assert_eq!(v.display_name(), "Windows 11 (build 22621)");
        // 6.1 -> Windows 7.
        let v7 = parse_win_version_from_wim_xml(SAMPLE_WIM_XML, 2);
        assert_eq!((v7.major, v7.minor), (7, 0));
        assert_eq!(v7.display_name(), "Windows 7.0 (build 7601)");
        // Missing index -> zero version.
        assert_eq!(
            parse_win_version_from_wim_xml(SAMPLE_WIM_XML, 9),
            WinVersion::default()
        );
        // XP (5.1) -> unsupported.
        let xp = "<WIM><IMAGE INDEX=\"1\"><WINDOWS><VERSION><MAJOR>5</MAJOR><MINOR>1</MINOR><BUILD>2600</BUILD><SPBUILD>0</SPBUILD></VERSION></WINDOWS></IMAGE></WIM>";
        assert_eq!(parse_win_version_from_wim_xml(xp, 0).major, 0);
    }

    #[test]
    fn editions_parsing_and_host_match() {
        let eds = parse_editions_from_wim_xml(SAMPLE_WIM_XML);
        assert_eq!(eds.len(), 3);
        assert_eq!(eds[0].index, 1);
        assert_eq!(eds[0].display_name, "Windows 11 Pro");
        // No DISPLAYNAME -> DESCRIPTION fallback.
        assert_eq!(eds[1].display_name, "Windows 11 Home Edition");
        assert_eq!(eds[1].name, "Windows 11 Home");
        assert_eq!(match_host_edition(&eds, "Pro"), Some(0));
        assert_eq!(match_host_edition(&eds, "Home"), Some(1));
        assert_eq!(match_host_edition(&eds, "Enterprise"), None);
        assert_eq!(match_host_edition(&eds, ""), None);
    }

    #[test]
    fn ui_language_from_boot_wim_xml() {
        // IMAGE[1] (second image) has no LANGUAGES -> default en-US.
        assert_eq!(ui_language_from_wim_xml(SAMPLE_WIM_XML), "en-US");
        let xml = "<WIM><IMAGE INDEX=\"1\"><WINDOWS><LANGUAGES><LANGUAGE>fr-FR</LANGUAGE></LANGUAGES></WINDOWS></IMAGE><IMAGE INDEX=\"2\"><WINDOWS><LANGUAGES><LANGUAGE>de-DE</LANGUAGE></LANGUAGES></WINDOWS></IMAGE></WIM>";
        assert_eq!(ui_language_from_wim_xml(xml), "de-DE");
    }

    #[test]
    fn winpe_plan_and_patches() {
        let amd64 = WinPeKind {
            amd64: true,
            minint: false,
            uses_minint: false,
        };
        // Rufus quirk: ntdetect.com / setupldr.bin come from
        // basedir[2 * (index / 2)] = basedir[0] = "i386" even for AMD64;
        // only txtsetup.sif comes from basedir[index] = "amd64".
        assert_eq!(winpe_basedir(amd64), ("i386", "amd64"));
        let plan = winpe_plan('E', amd64);
        assert!(plan.patch_setupldr);
        assert!(plan.insert_setup_source_device);
        let minint = WinPeKind {
            amd64: false,
            minint: true,
            uses_minint: true,
        };
        assert_eq!(winpe_basedir(minint), ("minint", "minint"));
        assert!(!winpe_plan('E', minint).patch_setupldr);

        let mut buf = vec![0u8; 0x3000];
        buf[0x2060] = 0x74;
        buf[0x2061] = 0x03;
        assert!(patch_setupldr_crc(&mut buf));
        assert_eq!((buf[0x2060], buf[0x2061]), (0xEB, 0x1A));
        assert!(!patch_setupldr_crc(&mut buf));

        let mut disk = b"boot rdisk(0) and rdisk(0) again".to_vec();
        assert!(patch_rdisk_zero(&mut disk));
        assert_eq!(&disk[..], b"boot rdisk(1) and rdisk(0) again");

        let mut img = b"\\minint\\txtsetup.sif".to_vec();
        assert_eq!(
            replace_path_in_image(&mut img, b"\\minint\\", b"\\i386\\"),
            Some(0)
        );
        assert_eq!(&img[..], b"\\i386\\\0\0txtsetup.sif");
        assert_eq!(
            replace_path_in_image(&mut img, b"\\minint\\", b"\\i386\\"),
            None
        );
    }

    #[test]
    fn xml_escape_basics() {
        assert_eq!(xml_escape("a&b<c>d\"e"), "a&amp;b&lt;c&gt;d&quot;e");
        assert_eq!(xml_escape("plain"), "plain");
    }

    #[test]
    fn insert_setup_source_device_rules() {
        let with_section = "[Data]\nfoo=1\n[SetupData]\nSetupSourcePath = \"\\\\\"\n";
        let out = insert_setup_source_device(with_section);
        assert!(
            out.contains("[SetupData]\nSetupSourceDevice = \"\\device\\harddisk1\\partition1\"")
        );
        assert_eq!(out.matches("SetupSourceDevice").count(), 1);
        // No section -> appended.
        let plain = "foo=1\n";
        let out = insert_setup_source_device(plain);
        assert!(
            out.ends_with("[SetupData]\nSetupSourceDevice = \"\\device\\harddisk1\\partition1\"")
        );
        // CRLF preserved.
        let crlf = "[SetupData]\r\nx=1\r\n";
        let out = insert_setup_source_device(crlf);
        assert!(out.contains("[SetupData]\r\nSetupSourceDevice"));
    }

    #[test]
    fn read_wim_xml_from_header_and_scan() {
        // Synthetic WIM: 208-byte header + UTF-16LE XML at offset 256.
        let xml = "<WIM><IMAGE INDEX=\"1\"><NAME>Windows 11 Pro</NAME></IMAGE></WIM>";
        let xml_utf16: Vec<u8> = xml.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        let mut data = vec![0u8; 256 + xml_utf16.len()];
        data[..8].copy_from_slice(b"MSWIM\0\0\0");
        // rhXmlData at 72: liOriginalSize @72, liSize @80, liOffset @88.
        data[80..88].copy_from_slice(&(xml_utf16.len() as u64).to_le_bytes());
        data[88..96].copy_from_slice(&256u64.to_le_bytes());
        data[256..].copy_from_slice(&xml_utf16);
        let got = read_wim_xml(&data).unwrap();
        assert_eq!(got, xml);
        assert_eq!(parse_editions_from_wim_xml(&got)[0].name, "Windows 11 Pro");
        // Header corrupt -> fallback scan still finds it.
        let mut broken = data.clone();
        broken[0] = b'X';
        assert_eq!(read_wim_xml(&broken).unwrap(), xml);
        // Nothing there -> None.
        assert!(read_wim_xml(b"not a wim at all").is_none());
    }

    #[test]
    fn read_wim_xml_file_roundtrip() {
        let dir = std::env::temp_dir().join("kalaboot-wue-xml-test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("install.wim");
        let xml = "<WIM><IMAGE INDEX=\"1\"><NAME>Windows 11 Pro</NAME></IMAGE></WIM>";
        let xml_utf16: Vec<u8> = xml.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        let mut data = vec![0u8; 256 + xml_utf16.len()];
        data[..8].copy_from_slice(b"MSWIM\0\0\0");
        data[80..88].copy_from_slice(&(xml_utf16.len() as u64).to_le_bytes());
        data[88..96].copy_from_slice(&256u64.to_le_bytes());
        data[256..].copy_from_slice(&xml_utf16);
        std::fs::write(&path, &data).unwrap();
        assert_eq!(read_wim_xml_file(&path).unwrap().unwrap(), xml);
        let _ = std::fs::remove_file(&path);
    }
}
