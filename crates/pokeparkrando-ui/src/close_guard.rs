use eframe::egui;

#[derive(Clone, Copy)]
pub(crate) enum BlockingActivity {
    ImportingOriginal,
    CreatingPatchedIso,
    InstallingUpdate,
}

#[derive(Default)]
pub(crate) struct CloseGuard {
    pending: Option<BlockingActivity>,
    allow_close: bool,
}

enum CloseDecision {
    KeepWorking,
    ExitAnyway,
}

impl CloseGuard {
    pub(crate) fn show(&mut self, context: &egui::Context, activity: Option<BlockingActivity>) {
        let close_requested = context.input(|input| input.viewport().close_requested());
        if close_requested && !self.allow_close {
            let Some(activity) = activity else {
                return;
            };
            context.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pending = Some(activity);
        }

        let Some(_pending) = self.pending else {
            return;
        };
        let Some(activity) = activity else {
            self.allow_close = true;
            self.pending = None;
            context.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        self.pending = Some(activity);

        let response = egui::Modal::new(egui::Id::new("close-guard-modal")).show(context, |ui| {
            let _heading = ui.heading("Operation in progress");
            let _operation = ui.label(activity_description(activity));
            let _warning = ui.label(
                "Exiting now will stop this operation. You will need to start it again later",
            );
            ui.add_space(8.0);

            let mut decision = None;
            let _actions = ui.horizontal(|ui| {
                if ui.button("Keep working").clicked() {
                    decision = Some(CloseDecision::KeepWorking);
                }
                if ui.button("Exit and stop").clicked() {
                    decision = Some(CloseDecision::ExitAnyway);
                }
            });
            decision
        });

        let should_close = response.should_close();
        let decision = response
            .inner
            .or_else(|| should_close.then_some(CloseDecision::KeepWorking));
        match decision {
            Some(CloseDecision::KeepWorking) => self.pending = None,
            Some(CloseDecision::ExitAnyway) => {
                self.allow_close = true;
                self.pending = None;
                context.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            None => {}
        }
    }
}

fn activity_description(activity: BlockingActivity) -> &'static str {
    match activity {
        BlockingActivity::ImportingOriginal => "An original game is currently being imported",
        BlockingActivity::CreatingPatchedIso => "A patched ISO is currently being created",
        BlockingActivity::InstallingUpdate => "An application update is currently being installed",
    }
}
