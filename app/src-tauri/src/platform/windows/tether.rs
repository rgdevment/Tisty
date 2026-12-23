use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::process::Child;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectExtendedLimitInformation, SetInformationJobObject,
};

use tisty_core::processes::{Tie, Tied};

use crate::platform::{Current, Tether};

struct Job(OwnedHandle);

impl Job {
    #[allow(unsafe_code)]
    fn limited(&self, flags: JOB_OBJECT_LIMIT) -> std::io::Result<()> {
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = flags;
        // SAFETY: the job handle is ours while this lives, and the limits are read during the call alone.
        unsafe {
            SetInformationJobObject(
                HANDLE(self.0.as_raw_handle()),
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                std::mem::size_of_val(&limits) as u32,
            )?;
        }
        Ok(())
    }
}

impl Tie for Job {
    fn loosed(self: Box<Self>) {
        let _ = self.limited(JOB_OBJECT_LIMIT::default());
    }
}

impl Tether for Current {
    // The job ends with its last handle, and Tisty holds the only one: however Tisty ends, so does all in it.
    #[allow(unsafe_code)]
    fn tethered(&self, child: &Child) -> std::io::Result<Tied> {
        // SAFETY: the job handle is ours from here on.
        let job = Job(unsafe { OwnedHandle::from_raw_handle(CreateJobObjectW(None, None)?.0) });
        job.limited(JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE)?;
        // SAFETY: both handles are alive in this call: the job is ours and the child is in the caller's hands.
        unsafe {
            AssignProcessToJobObject(HANDLE(job.0.as_raw_handle()), HANDLE(child.as_raw_handle()))?;
        }
        Ok(Box::new(job))
    }
}
