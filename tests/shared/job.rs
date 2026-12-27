//! For tests on Windows that start programs: all of them end with the test, also if it is stopped.

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};
use windows::core::Owned;

pub struct Job(Owned<HANDLE>);

impl Job {
    pub fn new() -> Self {
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: Windows gets the true size of what it reads, and the handle is new.
        unsafe {
            let job = Owned::new(CreateJobObjectW(None, None).unwrap());
            SetInformationJobObject(
                *job,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size_of_val(&limits) as u32,
            )
            .unwrap();
            Self(job)
        }
    }

    /// The process has to be open.
    pub fn add(&self, process: HANDLE) {
        // SAFETY: both handles are open.
        unsafe { AssignProcessToJobObject(*self.0, process) }.unwrap();
    }
}
