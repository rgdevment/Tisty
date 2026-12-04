use std::fs::Metadata;
use std::path::Path;

use crate::platform::{Current, FileStamp};
use crate::vouching::nanos;

impl FileStamp for Current {
    fn identity(&self, at: &Path, told: &Metadata) -> String {
        format!(
            "{}.{}",
            nanos(told.created()),
            known_as(at).unwrap_or_default()
        )
    }
}

#[allow(unsafe_code)]
fn known_as(at: &std::path::Path) -> Option<String> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Storage::FileSystem::{
        FILE_BASIC_INFO, FILE_ID_INFO, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ,
        FILE_SHARE_WRITE, FileBasicInfo, FileIdInfo, GetFileInformationByHandleEx,
    };

    // Attributes only: opening for its bytes would bring down a body a cloud left up there.
    let file = std::fs::OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES.0)
        .share_mode((FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE).0)
        .open(at)
        .ok()?;
    let mut info = FILE_BASIC_INFO::default();
    unsafe {
        GetFileInformationByHandleEx(
            HANDLE(file.as_raw_handle()),
            FileBasicInfo,
            (&raw mut info).cast(),
            std::mem::size_of::<FILE_BASIC_INFO>() as u32,
        )
    }
    .ok()?;
    // Two files made in one tick can share every date on ReFS; only the file id tells them apart.
    let mut id = FILE_ID_INFO::default();
    // FAT, exFAT and some shares give no id, and the change time alone still answers for a rewrite.
    let given = unsafe {
        GetFileInformationByHandleEx(
            HANDLE(file.as_raw_handle()),
            FileIdInfo,
            (&raw mut id).cast(),
            std::mem::size_of::<FILE_ID_INFO>() as u32,
        )
    }
    .is_ok();
    let named: String = if given {
        id.FileId
            .Identifier
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    } else {
        String::new()
    };
    let changed = if given || info.ChangeTime != 0 {
        info.ChangeTime
    } else {
        info.LastWriteTime
    };
    Some(format!("{changed}.{:x}.{named}", id.VolumeSerialNumber))
}
