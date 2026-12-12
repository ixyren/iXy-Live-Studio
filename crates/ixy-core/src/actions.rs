use crate::state::StudioState;
use std::collections::VecDeque;

/// Semantic studio action description for undo/redo history.
#[derive(Debug, Clone)]
pub struct StudioCommand {
    pub description: String,
    pub snapshot: StudioState,
}

/// Bounded undo/redo stack (50 snapshots) matching OBS Studio's scene/source undo system.
#[derive(Debug, Default)]
pub struct UndoStack {
    undo: VecDeque<StudioCommand>,
    redo: Vec<StudioCommand>,
    max_entries: usize,
}

impl UndoStack {
    pub fn new(max_entries: usize) -> Self {
        Self {
            undo: VecDeque::with_capacity(max_entries),
            redo: Vec::new(),
            max_entries: max_entries.max(1),
        }
    }

    /// Saves the pre-mutation state before applying a user edit.
    pub fn push(&mut self, description: impl Into<String>, before: &StudioState) {
        if self.undo.len() >= self.max_entries {
            self.undo.pop_front();
        }
        self.undo.push_back(StudioCommand {
            description: description.into(),
            snapshot: before.clone(),
        });
        self.redo.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo_label(&self) -> Option<&str> {
        self.undo.back().map(|c| c.description.as_str())
    }

    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|c| c.description.as_str())
    }

    pub fn undo(&mut self, current: &mut StudioState) -> Option<String> {
        let cmd = self.undo.pop_back()?;
        let runtime_outputs = current.outputs.clone();
        let runtime_telemetry = current.telemetry.clone();
        self.redo.push(StudioCommand {
            description: cmd.description.clone(),
            snapshot: current.clone(),
        });
        *current = cmd.snapshot;
        current.outputs = runtime_outputs;
        current.telemetry = runtime_telemetry;
        Some(cmd.description)
    }

    pub fn redo(&mut self, current: &mut StudioState) -> Option<String> {
        let cmd = self.redo.pop()?;
        let runtime_outputs = current.outputs.clone();
        let runtime_telemetry = current.telemetry.clone();
        self.undo.push_back(StudioCommand {
            description: cmd.description.clone(),
            snapshot: current.clone(),
        });
        *current = cmd.snapshot;
        current.outputs = runtime_outputs;
        current.telemetry = runtime_telemetry;
        Some(cmd.description)
    }
}
