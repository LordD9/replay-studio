use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System};

/// Tells the queue whether a game is running, so uploads never compete with a match.
pub trait GameWatch {
    fn game_running(&mut self) -> bool;
}

/// Looks for any of the given executable names, compared without case.
#[derive(Debug)]
pub struct ProcessWatch {
    names: Vec<String>,
    system: System,
}

impl ProcessWatch {
    pub fn new(names: &[&str]) -> Self {
        Self {
            names: names.iter().map(|n| n.to_lowercase()).collect(),
            system: System::new_with_specifics(RefreshKind::nothing().with_processes(ProcessRefreshKind::nothing())),
        }
    }
}

impl GameWatch for ProcessWatch {
    fn game_running(&mut self) -> bool {
        self.system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
        self.system
            .processes()
            .values()
            .any(|p| self.names.iter().any(|n| p.name().to_string_lossy().to_lowercase() == *n))
    }
}
