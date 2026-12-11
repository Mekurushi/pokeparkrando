use std::collections::VecDeque;

use eframe::egui;

use super::AppError;
use super::report::ErrorReport;
use crate::ui::copy_button;

#[derive(Default)]
pub(crate) struct ErrorComponent {
    reports: VecDeque<ErrorReport>,
}

impl ErrorComponent {
    pub(crate) fn push(&mut self, error: impl Into<AppError>) {
        self.reports.push_back(ErrorReport::from(error.into()));
    }

    pub(crate) fn show(&mut self, context: &egui::Context) {
        let Some(report) = self.reports.front() else {
            return;
        };

        let response = egui::Modal::new(egui::Id::new("error-modal")).show(context, |ui| {
            let _heading = ui.heading(&report.title);
            let _message = ui.label(&report.message);
            if let Some(details) = &report.details {
                ui.add_space(8.0);
                let content_size = context.content_rect().size();
                let _details = egui::ScrollArea::vertical()
                    .max_width(content_size.x * 0.75)
                    .max_height(content_size.y * 0.4)
                    .show(ui, |ui| {
                        let _text = ui.add(
                            egui::Label::new(egui::RichText::new(details).monospace())
                                .wrap()
                                .selectable(true),
                        );
                    });
                ui.add_space(8.0);
                let _copy = copy_button(
                    ui,
                    ("error-details-copied", details),
                    details,
                    "Copy details",
                );
            }
            ui.add_space(8.0);
            ui.button("Close").clicked()
        });

        if response.inner || response.should_close() {
            let _removed = self.reports.pop_front();
        }
    }
}
