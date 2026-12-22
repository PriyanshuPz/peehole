use gpui::Context;

use crate::{
    app::state::PeeHole,
    updater::{client::check_for_updates, state::UpdateState},
};

impl PeeHole {
    pub fn check_updates(&mut self, cx: &mut Context<Self>) {
        if self.updates.status.is_busy() {
            return;
        }

        let channel = self.settings.updates.channel;

        self.updates.status = UpdateState::Checking;

        let executor = cx.background_executor().clone();

        self.updates.task = Some(cx.spawn(async move |this, cx| {
            let result = executor
                .spawn(async move { check_for_updates(channel) })
                .await;

            let _ = this.update(cx, |this, cx| {
                this.updates.status = match result {
                    Ok(Some(update)) => UpdateState::Available(update),

                    Ok(None) => UpdateState::UpToDate,

                    Err(error) => UpdateState::Failed(error),
                };

                cx.notify();
            });
        }));

        cx.notify();
    }

    pub fn init_updates(&mut self, cx: &mut Context<Self>) {
        if self.settings.updates.automatic_check {
            self.check_updates(cx);
        }
    }

    pub fn open_release_notes(&self) {
        let url = match self.updates.status.available() {
            Some(update) => update.release_url.as_str(),
            None => "https://github.com/priyanshupz/peehole/releases",
        };

        let _ = open::that_detached(url);
    }

    pub fn open_repository(&self) {
        let _ = open::that_detached("https://github.com/priyanshupz/peehole");
    }

    pub fn report_bug(&self) {
        let _ = open::that_detached("https://github.com/priyanshupz/peehole/issues/new");
    }

    #[cfg(debug_assertions)]
    pub fn mock_update(&mut self, cx: &mut Context<Self>) {
        use crate::updater::release::{AvailableUpdate, ReleaseAsset};

        self.updates.status = UpdateState::Available(AvailableUpdate {
            version: semver::Version::new(0, 3, 0),
            name: "PeeHole v0.3.0".into(),
            notes: "Test update".into(),
            release_url: "https://github.com/priyanshupz/peehole/releases".into(),
            installer: ReleaseAsset {
                name: "PeeHole-v0.3.0-windows-x64-setup.exe".into(),
                size: 1024,
                browser_download_url: String::new(),
                digest: None,
            },
            checksums: None,
        });

        cx.notify();
    }
}
