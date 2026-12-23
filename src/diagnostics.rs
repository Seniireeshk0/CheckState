//! Лише читання. Кожна група має власну COM-квартиру й окремий потік.
use crate::{
    i18n::t,
    model::{self, Card, Device, Disk},
};
use std::{
    collections::HashMap,
    ffi::OsString,
    fs::OpenOptions,
    io::{self, Read},
    os::windows::{ffi::OsStringExt, fs::OpenOptionsExt, io::AsRawHandle, process::CommandExt},
    path::PathBuf,
    process::{Command, Stdio},
    ptr::null_mut,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
use windows::{
    Devices::Power::Battery,
    Win32::System::{
        Com::*,
        Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE},
    },
};
use windows_sys::Win32::{
    Foundation::FreeLibrary,
    System::{Ioctl::*, LibraryLoader::*, SystemInformation::*, IO::DeviceIoControl},
};
use wmi::{COMLibrary, Variant, WMIConnection};
type Row = HashMap<String, Variant>;
const CIM: &str = r"ROOT\CIMV2";
const STORE: &str = r"ROOT\Microsoft\Windows\Storage";
const FVE: &str = r"ROOT\CIMV2\Security\MicrosoftVolumeEncryption";
const TPM: &str = r"ROOT\CIMV2\Security\MicrosoftTpm";
const BAT: &str = r"ROOT\WMI";
const CREATE_NO_WINDOW: u32 = 0x08000000;
trait Fields {
    fn s(&self, k: &str) -> Option<String>;
    fn num(&self, k: &str) -> Option<u64> {
        self.s(k)?.parse().ok()
    }
}
impl Fields for Row {
    fn s(&self, k: &str) -> Option<String> {
        use Variant::*;
        let v = match self.get(k)? {
            String(v) => v.trim().to_owned(),
            UI1(v) => v.to_string(),
            UI2(v) => v.to_string(),
            UI4(v) => v.to_string(),
            UI8(v) => v.to_string(),
            I1(v) => v.to_string(),
            I2(v) => v.to_string(),
            I4(v) => v.to_string(),
            I8(v) => v.to_string(),
            Bool(v) => v.to_string(),
            _ => return None,
        };
        (!v.is_empty()).then_some(v)
    }
}
struct Probe {
    com: Option<COMLibrary>,
    device: Device,
    denied: bool,
    errors: Vec<String>,
}
impl Probe {
    fn rows(&mut self, ns: &str, sql: &str) -> Option<Vec<Row>> {
        let com = self.com?;
        let query = || -> Result<Vec<Row>, String> {
            let con = WMIConnection::with_namespace_path(ns, com).map_err(|e| e.to_string())?;
            if ns == FVE || ns == TPM {
                // Захищені простори імен потребують конфіденційності пакетів RPC.
                unsafe {
                    CoSetProxyBlanket(
                        &con.svc,
                        RPC_C_AUTHN_WINNT,
                        RPC_C_AUTHZ_NONE,
                        None,
                        RPC_C_AUTHN_LEVEL_PKT_PRIVACY,
                        RPC_C_IMP_LEVEL_IMPERSONATE,
                        None,
                        EOAC_NONE,
                    )
                }
                .map_err(|e| e.to_string())?;
            }
            con.raw_query(sql).map_err(|e| e.to_string())
        };
        match query() {
            Ok(v) => Some(v),
            Err(e) => {
                let lower = e.to_ascii_lowercase();
                if [
                    "80041003",
                    "80070005",
                    "access denied",
                    "access is denied",
                    "-2147217405",
                    "-2147024891",
                ]
                .iter()
                .any(|code| lower.contains(code))
                {
                    self.denied = true;
                }
                let class = sql
                    .split(" FROM ")
                    .nth(1)
                    .and_then(|v| v.split_whitespace().next())
                    .unwrap_or(ns);
                self.errors.push(format!(
                    "{} {class} · {e}",
                    t("Запит не виконано", "Запрос не выполнен", "Query failed")
                ));
                None
            }
        }
    }
    fn first(&mut self, ns: &str, sql: &str) -> Row {
        self.rows(ns, sql)
            .and_then(|v| v.into_iter().next())
            .unwrap_or_default()
    }
    fn identify(&mut self) -> Device {
        let system = self.first(
            CIM,
            "SELECT Manufacturer, Model, PCSystemType FROM Win32_ComputerSystem",
        );
        let enclosure = self.first(CIM, "SELECT ChassisTypes FROM Win32_SystemEnclosure");
        let chassis = match enclosure.get("ChassisTypes") {
            Some(Variant::Array(values)) => values
                .iter()
                .find_map(|v| match v {
                    Variant::UI2(n) => Some(u64::from(*n)),
                    Variant::I4(n) => u64::try_from(*n).ok(),
                    _ => None,
                })
                .unwrap_or(0),
            _ => 0,
        };
        Device::detect(
            &system.s("Manufacturer").unwrap_or_default(),
            &system.s("Model").unwrap_or_default(),
            chassis,
            system.num("PCSystemType").unwrap_or(0),
        )
    }
    fn hardware(&mut self) -> Card {
        let cpu = self
            .first(CIM, "SELECT Name FROM Win32_Processor")
            .s("Name");
        let mut kb = 0;
        let ram = if unsafe { GetPhysicallyInstalledSystemMemory(&mut kb) } != 0 && kb > 0 {
            kb.checked_mul(1024)
        } else {
            self.rows(CIM, "SELECT Capacity FROM Win32_PhysicalMemory")
                .and_then(|rows| {
                    rows.iter()
                        .try_fold(0u64, |v, r| v.checked_add(r.num("Capacity")?))
                })
                .filter(|&n| n > 0)
        };
        let mut card = model::hardware(&self.device, cpu, ram);
        for gpu in self
            .rows(CIM, "SELECT Name FROM Win32_VideoController")
            .unwrap_or_default()
        {
            if let Some(name) = gpu.s("Name") {
                card.line(t("Графіка", "Графика", "Graphics"), name)
            }
        }
        card
    }
    fn battery(&mut self) -> Card {
        if self.device.desktop {
            use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
            let mut status: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
            if unsafe { GetSystemPowerStatus(&mut status) } != 0 && status.BatteryFlag == 128 {
                return Card {
                    summary: t(
                        "Стаціонарний ПК · без батареї",
                        "Стационарный ПК · без батареи",
                        "Desktop PC · no battery",
                    )
                    .into(),
                    details: vec![t(
                        "Для цього пристрою знос батареї не оцінюється.",
                        "Для этого устройства износ батареи не оценивается.",
                        "Battery wear is not evaluated for this device.",
                    )
                    .into()],
                    ..Default::default()
                };
            }
        }
        let mut design = None;
        let mut full = None;
        if let Ok(r) = Battery::AggregateBattery().and_then(|b| b.GetReport()) {
            design = r
                .DesignCapacityInMilliwattHours()
                .and_then(|n| n.Value())
                .ok()
                .filter(|n| *n > 0)
                .map(|n| n as u64);
            full = r
                .FullChargeCapacityInMilliwattHours()
                .and_then(|n| n.Value())
                .ok()
                .filter(|n| *n > 0)
                .map(|n| n as u64);
        }
        let mut source = "Windows.Devices.Power";
        if design.is_none() || full.is_none() {
            let d = self.first(
                BAT,
                "SELECT InstanceName, DesignedCapacity FROM BatteryStaticData WHERE Active=TRUE",
            );
            let f = self
                .rows(
                    BAT,
                    "SELECT InstanceName, FullChargedCapacity \
                FROM BatteryFullChargedCapacity WHERE Active=TRUE",
                )
                .unwrap_or_default();
            if let Some(r) = f
                .iter()
                .find(|r| r.s("InstanceName") == d.s("InstanceName"))
            {
                design = d.num("DesignedCapacity");
                full = r.num("FullChargedCapacity");
                source = "WMI";
            }
        }
        let cycles = self
            .first(
                BAT,
                "SELECT CycleCount FROM BatteryCycleCount WHERE Active=TRUE",
            )
            .num("CycleCount")
            .filter(|&v| v < u32::MAX as u64);
        let mut c = model::battery(design, full, cycles);
        if design.is_some() && full.is_some() {
            c.line(
                t("Джерело ємності", "Источник ёмкости", "Capacity source"),
                source,
            );
        }
        c
    }
    fn disk(&mut self) -> Card {
        let Ok(letter) = drive() else {
            return Card::failed(t(
                "Не вдалося встановити системний том.",
                "Не удалось определить системный том.",
                "Could not determine the system volume.",
            ));
        };
        let partition = self.first(
            STORE,
            &format!("SELECT DiskNumber FROM MSFT_Partition WHERE DriveLetter='{letter}'"),
        );
        let Some(index) = partition
            .num("DiskNumber")
            .or_else(|| {
                let boot = self.rows(STORE, "SELECT Number FROM MSFT_Disk WHERE IsBoot=TRUE")?;
                if boot.len() == 1 {
                    boot[0].num("Number")
                } else {
                    None
                }
            })
            .or_else(|| {
                let partitions = self.rows(
                    CIM,
                    &format!(
                        "ASSOCIATORS OF {{Win32_LogicalDisk.DeviceID='{letter}:'}} \
                 WHERE AssocClass=Win32_LogicalDiskToPartition"
                    ),
                )?;
                let n = partitions.first()?.num("DiskIndex")?;
                partitions
                    .iter()
                    .all(|r| r.num("DiskIndex") == Some(n))
                    .then_some(n)
            })
        else {
            return Card::failed(t(
                "Не визначено диск із Windows. Перевірте доступ до служби сховища.",
                "Не определён диск с Windows. Проверьте доступ к службе хранилища.",
                "Could not identify the Windows drive. Check Storage service access.",
            ));
        };
        let os = self.first(
            STORE,
            &format!(
                "SELECT Number, FriendlyName, BusType, Size, SerialNumber, HealthStatus \
             FROM MSFT_Disk WHERE Number={index}"
            ),
        );
        let drives=self.rows(CIM,"SELECT Index, Model, Size, PNPDeviceID, SerialNumber, InterfaceType FROM Win32_DiskDrive").unwrap_or_default();
        let fallback = drives
            .iter()
            .find(|r| r.num("Index") == Some(index))
            .cloned()
            .unwrap_or_default();
        let physical = self
            .rows(
                STORE,
                "SELECT DeviceId, FriendlyName, MediaType, \
            SerialNumber, Size, HealthStatus FROM MSFT_PhysicalDisk",
            )
            .unwrap_or_default();
        let serial = os.s("SerialNumber").or_else(|| fallback.s("SerialNumber"));
        let p = physical
            .iter()
            .find(|p| serial.is_some() && p.s("SerialNumber") == serial)
            .or_else(|| {
                physical.iter().find(|p| {
                    p.num("DeviceId") == Some(index)
                        && p.num("Size") == os.num("Size")
                        && (serial.is_none() || p.s("SerialNumber").is_none())
                })
            })
            .cloned()
            .unwrap_or_default();
        let physical_id = p.num("DeviceId").unwrap_or(index);
        let counters = self
            .rows(
                STORE,
                "SELECT DeviceId, Wear, Temperature, PowerOnHours, ReadErrorsUncorrected, \
             WriteErrorsUncorrected FROM MSFT_StorageReliabilityCounter",
            )
            .unwrap_or_default()
            .into_iter()
            .find(|r| r.num("DeviceId") == Some(physical_id))
            .unwrap_or_default();
        let nvme = os.num("BusType") == Some(17);
        let mut d = Disk {
            model: p
                .s("FriendlyName")
                .or_else(|| os.s("FriendlyName"))
                .or_else(|| fallback.s("Model")),
            bytes: os
                .num("Size")
                .or_else(|| p.num("Size"))
                .or_else(|| fallback.num("Size")),
            ssd: match p.num("MediaType") {
                Some(4) => Some(true),
                Some(3 | 5) => Some(false),
                _ if nvme => Some(true),
                _ => None,
            },
            health: [p.num("HealthStatus"), os.num("HealthStatus")]
                .into_iter()
                .flatten()
                .filter(|v| *v <= 2)
                .max(),
            dell: self.device.dell,
            hours: counters.num("PowerOnHours"),
            wear: counters.num("Wear").filter(|v| *v <= 100),
            temp: counters.num("Temperature").filter(|v| *v > 0 && *v < 255),
            read: counters.num("ReadErrorsUncorrected"),
            write: counters.num("WriteErrorsUncorrected"),
            ..Default::default()
        };
        let bus = os.num("BusType");
        if nvme || matches!(bus, None | Some(0 | 1 | 8 | 11)) {
            if let Err(e) = nvme_log(index, &mut d) {
                if nvme {
                    self.denied |= e.kind() == io::ErrorKind::PermissionDenied;
                    self.errors.push(format!(
                        "{} · {e}",
                        t(
                            "Журнал NVMe недоступний",
                            "Журнал NVMe недоступен",
                            "NVMe log unavailable",
                        )
                    ));
                }
            }
        }
        if !nvme && d.critical.is_none() && !matches!(bus, Some(12..=16)) {
            if let Err(e) = crate::smart::read_sata(index, &mut d) {
                if let Some(id) = fallback.s("PNPDeviceID") {
                    let query="SELECT InstanceName, VendorSpecific FROM MSStorageDriver_FailurePredictData WHERE Active=TRUE";
                    let rows = self.rows(BAT, query).unwrap_or_default();
                    for row in rows {
                        let Some(name) = row.s("InstanceName") else {
                            continue;
                        };
                        if !name.eq_ignore_ascii_case(&id)
                            && !name.eq_ignore_ascii_case(&format!("{id}_0"))
                        {
                            continue;
                        }
                        if let Some(Variant::Array(values)) = row.get("VendorSpecific") {
                            let page: Option<Vec<u8>> = values
                                .iter()
                                .map(|v| match v {
                                    Variant::UI1(n) => Some(*n),
                                    _ => None,
                                })
                                .collect();
                            if let Some(page) = page {
                                crate::smart::apply_ata(&mut d, &page, "WMI");
                            }
                        }
                    }
                }
                if d.sata.is_none() {
                    self.denied |= e.kind() == io::ErrorKind::PermissionDenied;
                    self.errors.push(format!(
                        "{} · {e}",
                        t(
                            "SMART ATA недоступний",
                            "SMART ATA недоступен",
                            "SATA SMART unavailable",
                        )
                    ));
                }
            }
        }
        if d.ssd == Some(false) {
            d.wear = None;
        }
        let mut c = model::disk(d);
        if let Some(bus) = bus {
            c.line(
                t("Інтерфейс", "Интерфейс", "Interface"),
                match bus {
                    1 => "SCSI",
                    3 => "ATA",
                    7 => "USB",
                    8 => "RAID",
                    11 => "SATA",
                    12 => "SD",
                    13 => "MMC",
                    14 | 15 => t("Віртуальний", "Виртуальный", "Virtual"),
                    16 => "Storage Spaces",
                    17 => "NVMe",
                    _ => t("Інший", "Другой", "Other"),
                },
            );
        }
        c.line(
            t("Том Windows", "Том Windows", "Windows volume"),
            format!("{letter}: · {} #{index}", t("диск", "диск", "disk")),
        );
        for row in drives {
            let Some(other) = row.num("Index").filter(|n| *n != index) else {
                continue;
            };
            let name = row.s("Model").unwrap_or_else(|| model::unknown().into());
            let mut line = vec![name];
            if let Some(size) = row.num("Size") {
                line.push(format!("{:.1} {}", size as f64 / 1e9, t("ГБ", "ГБ", "GB")));
            }
            if row.s("InterfaceType").as_deref() == Some("USB") {
                line.push("USB".into());
            }
            if let Some(disk) = physical.iter().find(|r| {
                row.s("SerialNumber").is_some() && r.s("SerialNumber") == row.s("SerialNumber")
            }) {
                if let Some(health) = disk.num("HealthStatus") {
                    line.push(
                        match health {
                            0 => "Healthy",
                            1 => "Warning",
                            2 => "Unhealthy",
                            _ => model::unknown(),
                        }
                        .into(),
                    );
                }
            }
            c.line(
                &format!(
                    "{} #{other}",
                    t("Додатковий диск", "Дополнительный диск", "Secondary drive")
                ),
                line.join(" · "),
            );
        }
        c
    }
    fn corporate(&mut self) -> Card {
        let mdm = mdm().map_err(|e| self.errors.push(e)).ok();
        let text = dsreg().unwrap_or_else(|e| {
            self.errors.push(format!("dsregcmd · {e}"));
            String::new()
        });
        let domain = self
            .first(CIM, "SELECT PartOfDomain FROM Win32_ComputerSystem")
            .s("PartOfDomain")
            .and_then(|s| s.parse().ok());
        model::corporate(&text, mdm, domain)
    }
    fn devices(&mut self) -> Card {
        let Some(rows) = self
            .rows(
                CIM,
                "SELECT Name, PNPClass, ConfigManagerErrorCode \
            FROM Win32_PnPEntity WHERE Present=TRUE",
            )
            .filter(|r| !r.is_empty())
        else {
            return Card::failed(t(
                "Немає списку наявних пристроїв.",
                "Нет списка присутствующих устройств.",
                "No list of present devices available.",
            ));
        };
        let mut list = Vec::new();
        let mut unknown = 0;
        for r in &rows {
            match r.num("ConfigManagerErrorCode") {
                Some(0) => {}
                Some(code) => list.push((
                    r.s("Name")
                        .or_else(|| r.s("PNPClass"))
                        .unwrap_or_else(|| {
                            t(
                                "Невідомий пристрій",
                                "Неизвестное устройство",
                                "Unknown device",
                            )
                            .into()
                        }),
                    code,
                )),
                None => unknown += 1,
            }
        }
        let mut c = model::devices(list, unknown);
        c.line(
            t("Перевірено пристроїв", "Проверено устройств", "Devices checked"),
            rows.len(),
        );
        c
    }
    fn system(&mut self) -> Card {
        let os = self.first(
            CIM,
            "SELECT BuildNumber, Caption FROM Win32_OperatingSystem",
        );
        let active = self
            .rows(
                CIM,
                "SELECT LicenseStatus FROM SoftwareLicensingProduct \
            WHERE ApplicationID='55c92734-d682-4d71-983e-d6ec3f16059f' \
            AND PartialProductKey IS NOT NULL",
            )
            .and_then(|v| {
                let mut codes = v.iter().filter_map(|r| r.num("LicenseStatus")).peekable();
                codes.peek()?;
                Some(codes.any(|n| n == 1))
            });
        let tpm = self
            .rows(TPM, "SELECT SpecVersion FROM Win32_Tpm")
            .and_then(|v| match v.first() {
                Some(r) => r.s("SpecVersion"),
                None => Some(t("не виявлено", "не обнаружен", "not detected").into()),
            });
        let bit = drive()
            .ok()
            .map(|letter| {
                self.first(
                    FVE,
                    &format!(
                        "SELECT ProtectionStatus, ConversionStatus FROM Win32_EncryptableVolume \
             WHERE DriveLetter='{letter}:'"
                    ),
                )
            })
            .unwrap_or_default();
        let mut c = model::system(
            os.num("BuildNumber"),
            active,
            tpm,
            bit.num("ProtectionStatus"),
            bit.num("ConversionStatus"),
        );
        if let Some(edition) = os.s("Caption") {
            c.line(t("Випуск", "Выпуск", "Edition"), edition);
        }
        c
    }
}
fn system_dir() -> io::Result<PathBuf> {
    let mut buf = [0u16; 512];
    let len = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if len == 0 || len >= buf.len() {
        return Err(io::Error::last_os_error());
    }
    Ok(PathBuf::from(OsString::from_wide(&buf[..len])))
}
fn drive() -> io::Result<char> {
    system_dir()?
        .to_string_lossy()
        .chars()
        .next()
        .filter(char::is_ascii_alphabetic)
        .ok_or_else(|| {
            io::Error::other(t(
                "Немає літери системного диска",
                "Нет буквы системного диска",
                "System drive letter unavailable",
            ))
        })
}
fn mdm() -> Result<bool, String> {
    // Динамічне завантаження лише із System32. На урізаній ОС відсутність DLL
    // не має перешкоджати запуску решти перевірок.
    unsafe {
        let h = LoadLibraryExW(
            windows_sys::w!("MDMRegistration.dll"),
            null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        );
        if h.is_null() {
            return Err(format!("MDM · {}", io::Error::last_os_error()));
        }
        let result = if let Some(f) =
            GetProcAddress(h, c"IsDeviceRegisteredWithManagement".as_ptr().cast())
        {
            type Check = unsafe extern "system" fn(*mut i32, u32, *mut u16) -> i32;
            let check: Check = std::mem::transmute(f);
            let mut enrolled = 0;
            let hr = check(&mut enrolled, 0, null_mut());
            if hr == 0 {
                Ok(enrolled != 0)
            } else {
                Err(format!(
                    "{} · 0x{hr:08X}",
                    t("Запит MDM", "Запрос MDM", "MDM query")
                ))
            }
        } else {
            Err(t(
                "Системна функція MDM недоступна.",
                "Системная функция MDM недоступна.",
                "System MDM function unavailable.",
            )
            .into())
        };
        FreeLibrary(h);
        result
    }
}
fn dsreg() -> io::Result<String> {
    let mut child = Command::new(system_dir()?.join("dsregcmd.exe"))
        .arg("/status")
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut out = child
        .stdout
        .take()
        .ok_or_else(|| {
            io::Error::other(t(
                "Немає потоку даних",
                "Нет потока данных",
                "Output stream unavailable",
            ))
        })?;
    let reader = thread::Builder::new().spawn(move || {
        let mut buf = Vec::new();
        out.read_to_end(&mut buf)?;
        Ok::<_, io::Error>(buf)
    });
    let started = Instant::now();
    let result = (|| {
        let reader = reader?;
        loop {
            if let Some(status) = child.try_wait()? {
                if !status.success() {
                    return Err(io::Error::other(format!(
                        "{} {status}",
                        t("код виходу", "код выхода", "exit code")
                    )));
                }
                break;
            }
            if started.elapsed() > Duration::from_secs(12) {
                return Err(io::Error::other(t(
                    "перевищено час очікування",
                    "превышено время ожидания",
                    "timed out",
                )));
            }
            thread::sleep(Duration::from_millis(60));
        }
        let bytes = reader
            .join()
            .map_err(|_| io::Error::other(t("Помилка читання", "Ошибка чтения", "Read error")))??;
        if bytes.is_empty() {
            return Err(io::Error::other(t(
                "Порожня відповідь",
                "Пустой ответ",
                "Empty response",
            )));
        }
        Ok(
            if bytes.starts_with(&[255, 254]) || bytes.get(1) == Some(&0) {
                String::from_utf16_lossy(
                    &bytes
                        .chunks_exact(2)
                        .map(|b| u16::from_le_bytes([b[0], b[1]]))
                        .collect::<Vec<_>>(),
                )
            } else {
                String::from_utf8_lossy(&bytes).into_owned()
            },
        )
    })();
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}
// IOCTL_STORAGE_QUERY_PROPERTY, NVMe SMART / Health Information Log 02h.
// Лише запит властивості, без доступу на запис та надсилання довільних команд.
fn nvme_log(index: u64, d: &mut Disk) -> io::Result<()> {
    let file = OpenOptions::new()
        .access_mode(0)
        .share_mode(3)
        .open(format!(r"\\.\PhysicalDrive{index}"))?;
    let mut data = [0u32; 140]; // заголовок 8 + протокол 40 + дані 512
    let mut received = 0;
    let bytes = size_of_val(&data) as u32;
    data[..8].copy_from_slice(&[
        StorageDeviceProtocolSpecificProperty as u32,
        0,
        ProtocolTypeNvme as u32,
        NVMeDataTypeLogPage as u32,
        2,
        0,
        40,
        512,
    ]);
    let ptr = data.as_mut_ptr().cast();
    let ok = unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            IOCTL_STORAGE_QUERY_PROPERTY,
            ptr,
            bytes,
            ptr,
            bytes,
            &mut received,
            null_mut(),
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    if received < bytes || data[0] != 48 || data[1] != 48 || data[6] != 40 || data[7] < 512 {
        return Err(io::Error::other(t(
            "Некоректний заголовок SMART",
            "Некорректный заголовок SMART",
            "Invalid SMART header",
        )));
    }
    model::apply_nvme(&data[12..], d)
}
static BUSY: [AtomicBool; 6] = [const { AtomicBool::new(false) }; 6];
pub fn identify() -> Device {
    let Ok(com) = COMLibrary::new() else {
        return Device::detect("", "", 0, 0);
    };
    let mut p = Probe {
        com: Some(com),
        device: Device::default(),
        denied: false,
        errors: vec![],
    };
    let device = p.identify();
    unsafe { CoUninitialize() }
    device
}
pub fn start(device: &Device) -> mpsc::Receiver<(usize, Card)> {
    let (tx, rx) = mpsc::channel();
    let probes: [fn(&mut Probe) -> Card; 6] = [
        Probe::battery,
        Probe::disk,
        Probe::hardware,
        Probe::corporate,
        Probe::devices,
        Probe::system,
    ];
    for (i, run) in probes.into_iter().enumerate() {
        if BUSY[i].swap(true, Ordering::AcqRel) {
            let _ = tx.send((
                i,
                Card::failed(t(
                    "Попередній запит ще очікує відповіді Windows.",
                    "Предыдущий запрос ещё ожидает ответа Windows.",
                    "Previous query is still waiting for Windows.",
                )),
            ));
            continue;
        }
        let sender = tx.clone();
        let device = device.clone();
        let task = thread::Builder::new().spawn(move || {
            let result = std::panic::catch_unwind(|| {
                let mut errors = Vec::new();
                let com = COMLibrary::new()
                    .map_err(|e| {
                        errors.push(format!(
                            "{} · {e}",
                            t("Помилка COM", "Ошибка COM", "COM error")
                        ))
                    })
                    .ok();
                let mut p = Probe {
                    com,
                    errors,
                    device,
                    denied: false,
                };
                let mut card = run(&mut p);
                card.needs_admin =
                    p.denied && matches!(i, 1 | 5) && (card.incomplete || !card.notes.is_empty());
                card.details.extend(p.errors);
                if com.is_some() {
                    unsafe { CoUninitialize() }
                }
                card
            })
            .unwrap_or_else(|_| {
                Card::failed(t(
                    "Внутрішня помилка під час опитування Windows.",
                    "Внутренняя ошибка при опросе Windows.",
                    "Internal error while querying Windows.",
                ))
            });
            BUSY[i].store(false, Ordering::Release);
            let _ = sender.send((i, result));
        });
        if let Err(e) = task {
            BUSY[i].store(false, Ordering::Release);
            let _ = tx.send((
                i,
                Card::failed(format!(
                    "{} · {e}",
                    t(
                        "Не створено потік",
                        "Не удалось создать поток",
                        "Failed to spawn thread",
                    )
                )),
            ));
        }
    }
    rx
}
