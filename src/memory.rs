use crate::config::ReductMask;
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::time::Instant;
use windows_sys::Win32::Foundation::{
    CloseHandle, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE, LUID,
};
use windows_sys::Win32::Security::{
    AdjustTokenPrivileges, GetTokenInformation, LookupPrivilegeValueW, TokenElevation,
    LUID_AND_ATTRIBUTES, SE_INCREASE_QUOTA_NAME, SE_PRIVILEGE_ENABLED,
    SE_PROF_SINGLE_PROCESS_NAME, TOKEN_ADJUST_PRIVILEGES, TOKEN_ELEVATION, TOKEN_PRIVILEGES,
    TOKEN_QUERY,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FlushFileBuffers, GetDriveTypeW, GetLogicalDriveStringsW, FILE_SHARE_READ,
    FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::ProcessStatus::{K32GetPerformanceInfo, PERFORMANCE_INFORMATION};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

const DRIVE_FIXED: u32 = 3;

const SYSTEM_PAGEFILE_INFORMATION: u32 = 18;
const SYSTEM_FILECACHE_INFORMATION: u32 = 21;
const SYSTEM_MEMORY_LIST_INFORMATION: u32 = 80;
const SYSTEM_FILE_CACHE_INFORMATION_EX: u32 = 81;
const SYSTEM_COMBINE_PHYSICAL_MEMORY_INFORMATION: u32 = 130;
const SYSTEM_REGISTRY_RECONCILIATION_INFORMATION: u32 = 155;

#[repr(u32)]
enum SystemMemoryListCommand {
    MemoryEmptyWorkingSets = 2,
    MemoryFlushModifiedList = 3,
    MemoryPurgeStandbyList = 4,
    MemoryPurgeLowPriorityStandbyList = 5,
}

#[repr(C)]
struct SystemFileCacheInformation {
    current_size: usize,
    peak_size: usize,
    page_fault_count: u32,
    minimum_working_set: usize,
    maximum_working_set: usize,
    current_size_including_transition_in_pages: usize,
    peak_size_including_transition_in_pages: usize,
    transition_repurpose_count: u32,
    flags: u32,
}

#[repr(C)]
struct UnicodeString {
    length: u16,
    maximum_length: u16,
    buffer: *const u16,
}

#[repr(C)]
struct SystemPagefileInformation {
    next_entry_offset: u32,
    total_size: u32,
    total_in_use: u32,
    peak_usage: u32,
    page_file_name: UnicodeString,
}

#[repr(C)]
struct MemoryCombineInformationEx {
    handle: isize,
    pages_combined: usize,
    flags: u32,
}

#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtQuerySystemInformation(
        system_information_class: u32,
        system_information: *mut c_void,
        system_information_length: u32,
        return_length: *mut u32,
    ) -> i32;

    fn NtSetSystemInformation(
        system_information_class: u32,
        system_information: *const c_void,
        system_information_length: u32,
    ) -> i32;
}

impl ReductMask {
    pub const fn empty() -> Self {
        Self {
            working_set: false,
            system_file_cache: false,
            standby_priority0_list: false,
            standby_list: false,
            modified_list: false,
            combine_memory_lists: false,
            registry_cache: false,
            modified_file_cache: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MemoryBar {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub free_bytes: u64,
    pub percent: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MemorySnapshot {
    pub physical: MemoryBar,
    pub page_file: MemoryBar,
    pub system_cache: MemoryBar,
    pub is_elevated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanReport {
    pub freed_bytes: u64,
    pub freed_percent_points: i16,
    pub duration_ms: u64,
    pub regions_succeeded: u32,
    pub regions_failed: u32,
    pub status_message: String,
}

pub fn is_elevated() -> bool {
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut ret_len = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            (&mut elevation as *mut TOKEN_ELEVATION).cast(),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        );
        CloseHandle(token);
        ok != 0 && elevation.TokenIsElevated != 0
    }
}

pub fn enable_memory_privileges() {
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &mut token,
        ) == 0
        {
            return;
        }

        for priv_name in [SE_PROF_SINGLE_PROCESS_NAME, SE_INCREASE_QUOTA_NAME] {
            let mut luid = LUID {
                LowPart: 0,
                HighPart: 0,
            };
            if LookupPrivilegeValueW(std::ptr::null(), priv_name, &mut luid) != 0 {
                let tp = TOKEN_PRIVILEGES {
                    PrivilegeCount: 1,
                    Privileges: [LUID_AND_ATTRIBUTES {
                        Luid: luid,
                        Attributes: SE_PRIVILEGE_ENABLED,
                    }],
                };
                AdjustTokenPrivileges(
                    token,
                    0,
                    &tp,
                    size_of::<TOKEN_PRIVILEGES>() as u32,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                );
            }
        }
        CloseHandle(token);
    }
}

fn read_exact_pagefile(page_size: u64) -> Option<MemoryBar> {
    let mut buf = vec![0u8; 4096];
    let mut ret_len = 0u32;
    let status = unsafe {
        NtQuerySystemInformation(
            SYSTEM_PAGEFILE_INFORMATION,
            buf.as_mut_ptr().cast(),
            buf.len() as u32,
            &mut ret_len,
        )
    };
    if status < 0 || ret_len == 0 {
        return None;
    }

    let mut total_pages = 0u64;
    let mut used_pages = 0u64;
    let mut offset = 0usize;

    while offset + size_of::<SystemPagefileInformation>() <= buf.len() {
        let entry = unsafe { &*(buf.as_ptr().add(offset) as *const SystemPagefileInformation) };
        total_pages += entry.total_size as u64;
        used_pages += entry.total_in_use as u64;
        if entry.next_entry_offset == 0 {
            break;
        }
        offset += entry.next_entry_offset as usize;
    }

    if total_pages == 0 {
        return None;
    }

    let total_bytes = total_pages.saturating_mul(page_size);
    let used_bytes = used_pages.saturating_mul(page_size).min(total_bytes);
    let free_bytes = total_bytes.saturating_sub(used_bytes);
    let percent = ((used_bytes as f64 / total_bytes as f64) * 100.0)
        .round()
        .clamp(0.0, 100.0) as u8;

    Some(MemoryBar {
        total_bytes,
        used_bytes,
        free_bytes,
        percent,
    })
}

fn read_exact_system_cache() -> Option<MemoryBar> {
    let mut sfci: SystemFileCacheInformation = unsafe { zeroed() };
    let mut ret_len = 0u32;
    let status = unsafe {
        NtQuerySystemInformation(
            SYSTEM_FILECACHE_INFORMATION,
            (&mut sfci as *mut SystemFileCacheInformation).cast(),
            size_of::<SystemFileCacheInformation>() as u32,
            &mut ret_len,
        )
    };
    if status < 0 || sfci.peak_size == 0 {
        return None;
    }

    let total_bytes = sfci.peak_size as u64;
    let used_bytes = (sfci.current_size as u64).min(total_bytes);
    let free_bytes = total_bytes.saturating_sub(used_bytes);
    let percent = ((used_bytes as f64 / total_bytes as f64) * 100.0)
        .round()
        .clamp(0.0, 100.0) as u8;

    Some(MemoryBar {
        total_bytes,
        used_bytes,
        free_bytes,
        percent,
    })
}

pub fn read_memory_snapshot() -> MemorySnapshot {
    let mut mem_status: MEMORYSTATUSEX = unsafe { zeroed() };
    mem_status.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    let has_status = unsafe { GlobalMemoryStatusEx(&mut mem_status) } != 0;

    let mut perf: PERFORMANCE_INFORMATION = unsafe { zeroed() };
    perf.cb = size_of::<PERFORMANCE_INFORMATION>() as u32;
    let has_perf =
        unsafe { K32GetPerformanceInfo(&mut perf, size_of::<PERFORMANCE_INFORMATION>() as u32) }
            != 0;
    let page_size = if has_perf && perf.PageSize > 0 {
        perf.PageSize as u64
    } else {
        4096
    };

    let physical = if has_status {
        let total = mem_status.ullTotalPhys;
        let free = mem_status.ullAvailPhys;
        let used = total.saturating_sub(free);
        let percent = if total > 0 {
            ((used as f64 / total as f64) * 100.0).round().clamp(0.0, 100.0) as u8
        } else {
            mem_status.dwMemoryLoad as u8
        };
        MemoryBar {
            total_bytes: total,
            used_bytes: used,
            free_bytes: free,
            percent,
        }
    } else {
        MemoryBar::default()
    };

    let page_file = read_exact_pagefile(page_size).unwrap_or_else(|| {
        if has_status {
            let total = mem_status.ullTotalPageFile.saturating_sub(mem_status.ullTotalPhys);
            let free = mem_status.ullAvailPageFile.min(total);
            let used = total.saturating_sub(free);
            let percent = if total > 0 {
                ((used as f64 / total as f64) * 100.0).round().clamp(0.0, 100.0) as u8
            } else {
                0
            };
            MemoryBar {
                total_bytes: total,
                used_bytes: used,
                free_bytes: free,
                percent,
            }
        } else {
            MemoryBar::default()
        }
    });

    let system_cache = read_exact_system_cache().unwrap_or_else(|| {
        if has_perf {
            let cache_used = (perf.SystemCache as u64).saturating_mul(page_size);
            let phys_total = (perf.PhysicalTotal as u64).saturating_mul(page_size);
            let cache_free = phys_total.saturating_sub(cache_used);
            let percent = if phys_total > 0 {
                ((cache_used as f64 / phys_total as f64) * 100.0)
                    .round()
                    .clamp(0.0, 100.0) as u8
            } else {
                0
            };
            MemoryBar {
                total_bytes: phys_total,
                used_bytes: cache_used,
                free_bytes: cache_free,
                percent,
            }
        } else {
            MemoryBar::default()
        }
    });

    MemorySnapshot {
        physical,
        page_file,
        system_cache,
        is_elevated: is_elevated(),
    }
}

fn nt_memory_list_cmd(cmd: SystemMemoryListCommand) -> bool {
    let raw = cmd as u32;
    let status = unsafe {
        NtSetSystemInformation(
            SYSTEM_MEMORY_LIST_INFORMATION,
            (&raw as *const u32).cast(),
            size_of::<u32>() as u32,
        )
    };
    status >= 0
}

fn flush_modified_volume_caches() -> bool {
    let mut buf = [0u16; 512];
    let len = unsafe { GetLogicalDriveStringsW(buf.len() as u32, buf.as_mut_ptr()) };
    if len == 0 {
        return false;
    }

    let mut any_ok = false;
    let mut i = 0usize;
    while i < len as usize {
        let start = i;
        while i < len as usize && buf[i] != 0 {
            i += 1;
        }
        if i > start {
            let root = &buf[start..=i];
            if unsafe { GetDriveTypeW(root.as_ptr()) } == DRIVE_FIXED {
                let drive_letter = buf[start];
                let vol_path: [u16; 7] = [
                    b'\\' as u16,
                    b'\\' as u16,
                    b'.' as u16,
                    b'\\' as u16,
                    drive_letter,
                    b':' as u16,
                    0,
                ];
                let handle = unsafe {
                    CreateFileW(
                        vol_path.as_ptr(),
                        GENERIC_WRITE,
                        FILE_SHARE_READ | FILE_SHARE_WRITE,
                        std::ptr::null(),
                        OPEN_EXISTING,
                        0,
                        std::ptr::null_mut(),
                    )
                };
                if handle != INVALID_HANDLE_VALUE && !handle.is_null() {
                    if unsafe { FlushFileBuffers(handle) } != 0 {
                        any_ok = true;
                    }
                    unsafe { CloseHandle(handle) };
                }
            }
        }
        i += 1;
    }
    any_ok
}

pub fn clean_memory(mask: ReductMask) -> CleanReport {
    let started = Instant::now();
    enable_memory_privileges();

    let before = read_memory_snapshot();
    let mut ok_count = 0u32;
    let mut fail_count = 0u32;

    let mut record = |ok: bool| {
        if ok {
            ok_count += 1;
        } else {
            fail_count += 1;
        }
    };

    if mask.working_set {
        record(nt_memory_list_cmd(SystemMemoryListCommand::MemoryEmptyWorkingSets));
    }

    if mask.system_file_cache {
        let mut sfci: SystemFileCacheInformation = unsafe { zeroed() };
        sfci.minimum_working_set = usize::MAX;
        sfci.maximum_working_set = usize::MAX;
        let st = unsafe {
            NtSetSystemInformation(
                SYSTEM_FILE_CACHE_INFORMATION_EX,
                (&sfci as *const SystemFileCacheInformation).cast(),
                size_of::<SystemFileCacheInformation>() as u32,
            )
        };
        record(st >= 0);
    }

    if mask.standby_priority0_list {
        record(nt_memory_list_cmd(
            SystemMemoryListCommand::MemoryPurgeLowPriorityStandbyList,
        ));
    }

    if mask.standby_list {
        record(nt_memory_list_cmd(SystemMemoryListCommand::MemoryPurgeStandbyList));
    }

    if mask.modified_list {
        record(nt_memory_list_cmd(
            SystemMemoryListCommand::MemoryFlushModifiedList,
        ));
    }

    if mask.modified_file_cache {
        record(flush_modified_volume_caches());
    }

    if mask.registry_cache {
        let st = unsafe {
            NtSetSystemInformation(
                SYSTEM_REGISTRY_RECONCILIATION_INFORMATION,
                std::ptr::null(),
                0,
            )
        };
        record(st >= 0);
    }

    if mask.combine_memory_lists {
        let combine: MemoryCombineInformationEx = unsafe { zeroed() };
        let st = unsafe {
            NtSetSystemInformation(
                SYSTEM_COMBINE_PHYSICAL_MEMORY_INFORMATION,
                (&combine as *const MemoryCombineInformationEx).cast(),
                size_of::<MemoryCombineInformationEx>() as u32,
            )
        };
        record(st >= 0);
    }

    let after = read_memory_snapshot();
    let freed_bytes = before
        .physical
        .used_bytes
        .saturating_sub(after.physical.used_bytes);
    let freed_percent_points =
        before.physical.percent as i16 - after.physical.percent as i16;
    let duration_ms = started.elapsed().as_millis() as u64;

    let status_message = if !before.is_elevated && ok_count == 0 {
        "Administrator privileges required to clean system memory lists.".to_string()
    } else {
        format!(
            "Cleaned {} ({} ok, {} skipped) in {} ms",
            format_bytes(freed_bytes),
            ok_count,
            fail_count,
            duration_ms
        )
    };

    CleanReport {
        freed_bytes,
        freed_percent_points,
        duration_ms,
        regions_succeeded: ok_count,
        regions_failed: fail_count,
        status_message,
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.0} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}