#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Guard {
    pub home: &'static [&'static str],
    pub drives: &'static str,
    pub refuses_with: i32,
}

pub trait FolderGuard {
    const GUARD: Option<Guard>;
}
