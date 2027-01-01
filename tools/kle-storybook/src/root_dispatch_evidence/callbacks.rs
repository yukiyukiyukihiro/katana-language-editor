use super::{EguiTextCommandSurfaceRootEventChildClass as Class, StorybookDispatchEvidenceError};

type Record = (Class, usize);
const CLASSES: [Class; 9] = [
    Class::GlobalAction,
    Class::Text,
    Class::Toolbar,
    Class::Floating,
    Class::Search,
    Class::ContextMenu,
    katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventChildClass::StatusBar,
    katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventChildClass::DiagnosticsList,
    Class::SelectionDialog,
];

#[derive(Debug, Default)]
pub(super) struct CallbackTrace {
    records: ::std::vec::Vec<(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventChildClass,
        usize,
    )>,
}

impl CallbackTrace {
    pub(super) fn record(&mut self, class: Class, count: usize) {
        self.records.push((class, count));
    }

    pub(super) fn clear(&mut self) {
        self.records.clear();
    }

    pub(super) fn reconcile(
        &self,
        declared: &[Record],
    ) -> Result<Vec<Record>, StorybookDispatchEvidenceError> {
        let observed = declared
            .iter()
            .map(|(class, _)| {
                self.records
                    .iter()
                    .find(|(actual, _)| actual == class)
                    .copied()
            })
            .collect::<Option<Vec<_>>>();
        if self.records.len() == CLASSES.len()
            && CLASSES
                .iter()
                .all(|class| self.valid_class(*class, declared))
            && let Some(observed) = observed
        {
            return Ok(observed);
        }
        Err(StorybookDispatchEvidenceError::CallbackTraceMismatch {
            declared: declared.to_vec(),
            observed: self.records.clone(),
        })
    }

    fn valid_class(&self, class: Class, declared: &[Record]) -> bool {
        let mut observed = self.records.iter().filter(|(actual, _)| *actual == class);
        let Some((_, count)) = observed.next() else {
            return false;
        };
        if observed.next().is_some() {
            return false;
        }
        let mut expected = declared.iter().filter(|(actual, _)| *actual == class);
        match expected.next() {
            Some((_, value)) => *value == *count && expected.next().is_none(),
            None => class == Class::GlobalAction && *count == 0,
        }
    }
}

#[cfg(test)]
#[path = "callbacks/tests.rs"]
mod tests;
