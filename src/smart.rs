use crate::{
    i18n::t,
    model::{Card, Disk},
};

#[derive(Default, Debug)]
pub struct Ata {
    pub source: &'static str,
    pub life: Option<(u8, u8)>,
    pub reallocated: Option<u64>,
    pub reported: Option<u64>,
    pub offline: Option<u64>,
    pub pending: Option<u64>,
    pub crc: Option<u64>,
}
impl Ata {
    pub fn has_errors_data(&self) -> bool {
        self.reported.is_some() || self.offline.is_some()
    }
    pub fn errors(&self) -> bool {
        self.reported.unwrap_or(0) > 0
            || self.offline.unwrap_or(0) > 0
            || self.pending.unwrap_or(0) > 0
    }
    pub fn describe(&self, c: &mut Card) {
        c.line("SMART SATA", self.source);
        if let Some((id, n)) = self.life {
            c.line(
                &format!(
                    "{} {id:02X}",
                    t(
                        "Залишок ресурсу за SMART",
                        "Остаток ресурса по SMART",
                        "Remaining life via SMART",
                    )
                ),
                format!("{n}%"),
            );
        }
        for (key, value) in [
            (
                t(
                    "05 · Перепризначені сектори",
                    "05 · Переназначенные сектора",
                    "05 · Reallocated sectors",
                ),
                self.reallocated,
            ),
            (
                t(
                    "BB · Невиправлені помилки",
                    "BB · Неисправленные ошибки",
                    "BB · Reported uncorrectable",
                ),
                self.reported,
            ),
            (
                t(
                    "C5 · Нестабільні сектори",
                    "C5 · Нестабильные сектора",
                    "C5 · Current pending sectors",
                ),
                self.pending,
            ),
            (
                t(
                    "C6 · Невиправні сектори",
                    "C6 · Неисправимые сектора",
                    "C6 · Offline uncorrectable",
                ),
                self.offline,
            ),
            (
                t(
                    "C7 · Помилки інтерфейсу CRC",
                    "C7 · Ошибки интерфейса CRC",
                    "C7 · UltraDMA CRC errors",
                ),
                self.crc,
            ),
        ] {
            if let Some(n) = value {
                c.line(key, n)
            }
        }
        if self.reallocated.unwrap_or(0) > 0 {
            c.warn(t(
                "Диск має перепризначені сектори. Перевірте SMART.",
                "У диска есть переназначенные сектора. Проверьте SMART.",
                "Drive has reallocated sectors. Check SMART.",
            ));
        }
    }
}

// ATA SMART READ DATA contains 30 twelve-byte entries and a sector checksum.
// Byte 3 is the normalized current value, bytes 5..11 are vendor-specific.
pub fn apply_ata(d: &mut Disk, page: &[u8], source: &'static str) -> bool {
    if page.len() != 512 || page.iter().fold(0u8, |sum, v| sum.wrapping_add(*v)) != 0 {
        return false;
    }
    let model = d.model.as_deref().unwrap_or("").to_ascii_uppercase();
    let hynix = model.contains("HYNIX") && (model.contains("SC311") || model.contains("SC401"));
    let mut ata = Ata {
        source,
        ..Default::default()
    };
    let mut hours = None;
    let mut cycles = None;
    let mut temp = None;
    let mut known = false;
    for entry in page[2..362].chunks_exact(12) {
        let id = entry[0];
        let raw = u64::from_le_bytes([
            entry[5], entry[6], entry[7], entry[8], entry[9], entry[10], 0, 0,
        ]);
        match id {
            5 => ata.reallocated = Some(raw),
            9 => hours = Some(raw & 0xffff_ffff),
            12 => cycles = Some(raw),
            187 => ata.reported = Some(raw),
            190 if temp.is_none() && (1..=125).contains(&entry[5]) => temp = Some(entry[5] as u64),
            194 if (1..=125).contains(&entry[5]) => temp = Some(entry[5] as u64),
            197 => ata.pending = Some(raw),
            198 => ata.offline = Some(raw),
            199 => ata.crc = Some(raw),
            233 if hynix && entry[5] <= 100 => ata.life = Some((id, entry[5])),
            231 if model.contains("KINGSTON SA400") && entry[3] <= 100 => {
                ata.life = Some((id, entry[3]))
            }
            177 if model.contains("SAMSUNG SSD") && entry[3] <= 100 => {
                ata.life = Some((id, entry[3]))
            }
            _ => continue,
        }
        known = true;
    }
    if !known {
        return false;
    }
    if let Some((_, life)) = ata.life {
        d.ssd = Some(true);
        d.wear = Some(100 - life as u64);
    }
    d.temp = temp.or(d.temp);
    d.hours = hours.or(d.hours);
    d.cycles = cycles.or(d.cycles);
    d.sata = Some(ata);
    true
}

#[cfg(windows)]
pub fn read_sata(index: u64, d: &mut Disk) -> std::io::Result<()> {
    use std::{
        fs::OpenOptions,
        io,
        os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
        ptr::null_mut,
    };
    use windows_sys::Win32::System::{
        Ioctl::{IOCTL_STORAGE_PREDICT_FAILURE, SMART_RCV_DRIVE_DATA},
        IO::DeviceIoControl,
    };
    let path = format!(r"\\.\PhysicalDrive{index}");
    let file = OpenOptions::new()
        .access_mode(0)
        .share_mode(3)
        .open(&path)?;
    let mut output = [0u8; 516];
    let mut count = 0;
    let ok = unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            IOCTL_STORAGE_PREDICT_FAILURE,
            null_mut(),
            0,
            output.as_mut_ptr().cast(),
            516,
            &mut count,
            null_mut(),
        )
    };
    if ok != 0 && count == 516 {
        if output[..4] != [0; 4] {
            d.health = Some(2);
        }
        if apply_ata(d, &output[4..], "Windows Storage") {
            d.health.get_or_insert(0);
            return Ok(());
        }
    }
    // Windows requires a read/write handle for this IOCTL. The only command is SMART READ DATA.
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(3)
        .open(path)?;
    let mut request = [0u8; 32];
    request[..4].copy_from_slice(&512u32.to_le_bytes());
    request[4..11].copy_from_slice(&[
        0xd0,
        1,
        1,
        0x4f,
        0xc2,
        0xa0 | ((index as u8 & 1) << 4),
        0xb0,
    ]);
    request[12] = u8::try_from(index).map_err(|_| {
        io::Error::other(t(
            "Номер диска поза межами ATA",
            "Номер диска вне диапазона ATA",
            "Drive index out of ATA range",
        ))
    })?;
    let mut reply = [0u8; 528];
    let ok = unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            SMART_RCV_DRIVE_DATA,
            request.as_ptr().cast(),
            32,
            reply.as_mut_ptr().cast(),
            528,
            &mut count,
            null_mut(),
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    if count != 528 || reply[4] != 0 || !apply_ata(d, &reply[16..], "ATA READ DATA") {
        return Err(io::Error::other(t(
            "Драйвер не повернув коректні атрибути SMART",
            "Драйвер не вернул корректные атрибуты SMART",
            "Driver did not return valid SMART attributes",
        )));
    }
    Ok(())
}
