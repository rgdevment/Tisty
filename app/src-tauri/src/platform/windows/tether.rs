use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::process::Child;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};

use crate::platform::{Current, Tether};

impl Tether for Current {
    // The job ends with its last handle, and Tisty holds the only one: however Tisty ends, so does all in it.
    #[allow(unsafe_code)]
    fn tethered(&self, child: &Child) -> std::io::Result<Box<dyn Send>> {
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: the job handle is ours from here on, the child is alive in the caller's hands, and the limits are
        // read during the call alone.
        unsafe {
            let job = OwnedHandle::from_raw_handle(CreateJobObjectW(None, None)?.0);
            SetInformationJobObject(
                HANDLE(job.as_raw_handle()),
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                std::mem::size_of_val(&limits) as u32,
            )?;
            AssignProcessToJobObject(HANDLE(job.as_raw_handle()), HANDLE(child.as_raw_handle()))?;
            Ok(Box::new(job))
        }
    }
}
