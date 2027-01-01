use super::Visitor;
use syn::ext::IdentExt;

impl Visitor {
    pub(super) fn check_path_segments(&mut self, segments: &[syn::Ident]) {
        let names: Vec<_> = segments
            .iter()
            .map(|ident| ident.unraw().to_string())
            .collect();
        let canonical = names.first().is_some_and(|name| name == "katana_ui_core")
            && names.get(1).is_some_and(|name| name == "egui");
        let kuc = canonical
            || names
                .first()
                .is_some_and(|name| self.egui_aliases.contains(name));
        self.check_ui_origin(segments, &names, kuc, canonical);
        for ident in segments {
            self.check_dependency(ident);
            self.check_widget_type(ident);
            if ident.unraw() == "show" {
                self.reject(ident, "host show path is forbidden");
            }
            if !self
                .origins
                .is_dto_type_path(&names, &ident.unraw().to_string())
            {
                self.check_renderer_definition(ident);
            }
        }
    }

    fn check_ui_origin(
        &mut self,
        segments: &[syn::Ident],
        names: &[String],
        kuc: bool,
        canonical: bool,
    ) {
        if kuc
            && let Some(ident) = segments
                .iter()
                .skip(if canonical { 2 } else { 1 })
                .find(|ident| matches!(ident.unraw().to_string().as_str(), "Context" | "Ui"))
        {
            self.reject(ident, "KUC egui context or UI type");
        }
        if let Some(index) = self.origins.invalid_candidate_index(names) {
            self.reject(&segments[index], "ambiguous KUC DTO origin");
        }
        if !kuc && let Some(ident) = segments.iter().find(|ident| ident.unraw() == "egui") {
            self.reject(ident, "external egui dependency or path");
        }
    }
}
