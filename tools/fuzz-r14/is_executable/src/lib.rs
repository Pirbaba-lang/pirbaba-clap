// Minimal local stub: the real crate is not in the offline
// cargo cache. Only ValueHint::ExecutablePath filtering uses
// it; the harness does not capture that case as upstream-exact.
use std::path::Path;
pub trait IsExecutable {
    fn is_executable(&self) -> bool;
}
impl IsExecutable for Path {
    fn is_executable(&self) -> bool {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::metadata(self)
                .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
                .unwrap_or(false)
        }
        #[cfg(not(unix))]
        {
            self.is_file()
        }
    }
}
