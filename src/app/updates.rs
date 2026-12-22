use gpui::Context;
use std::{
    sync::{Arc, Mutex, atomic::AtomicBool, mpsc},
    thread,
    time::Duration,
};

use crate::{
    app::state::PeeHole,
    updater::{
        client::check_for_updates,
        download::{DownloadError, DownloadEvent, download_installer},
        state::UpdateState,
    },
};

impl PeeHole {
    pub fn check_updates(&mut self, cx: &mut Context<Self>) {
        if self.updates.status.is_busy()
            || matches!(self.updates.status, UpdateState::ReadyToInstall { .. })
        {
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
        let _ = open::that_detached(
            "https://github.com/priyanshupz/peehole/issues/new?template=bug_report.yml",
        );
    }

    pub fn download_update(&mut self, cx: &mut Context<Self>) {
        if self.updates.status.is_busy() {
            return;
        }

        let UpdateState::Available(update) = &self.updates.status else {
            return;
        };

        let update = update.clone();
        let total = update.installer.size;

        let cancellation = Arc::new(AtomicBool::new(false));

        self.updates.cancellation = Some(cancellation.clone());

        self.updates.status = UpdateState::Downloading {
            update: update.clone(),
            downloaded: 0,
            total,
        };

        let progress = Arc::new(Mutex::new(DownloadEvent::Progress {
            downloaded: 0,
            total,
        }));

        let (result_tx, result_rx) = mpsc::channel();

        let worker_update = update.clone();
        let worker_progress = progress.clone();

        let worker = thread::Builder::new()
            .name("peehole-updater".into())
            .spawn(move || {
                let result = download_installer(&worker_update, &cancellation, |event| {
                    if let Ok(mut progress) = worker_progress.lock() {
                        *progress = event;
                    }
                });

                let _ = result_tx.send(result);
            });

        if let Err(error) = worker {
            self.updates.cancellation = None;
            self.updates.status = UpdateState::Failed(format!("Failed to start download: {error}"));

            cx.notify();
            return;
        }

        let executor = cx.background_executor().clone();

        self.updates.task = Some(cx.spawn(async move |this, cx| {
            loop {
                match result_rx.try_recv() {
                    Ok(result) => {
                        let _ = this.update(cx, |this, cx| {
                            this.updates.cancellation = None;

                            this.updates.status = match result {
                                Ok(installer_path) => UpdateState::ReadyToInstall {
                                    update: update.clone(),
                                    installer_path,
                                },

                                Err(DownloadError::Cancelled) => {
                                    UpdateState::Available(update.clone())
                                }

                                Err(DownloadError::Failed(error)) => UpdateState::Failed(error),
                            };

                            cx.notify();
                        });

                        break;
                    }

                    Err(mpsc::TryRecvError::Disconnected) => {
                        let _ = this.update(cx, |this, cx| {
                            this.updates.cancellation = None;

                            this.updates.status =
                                UpdateState::Failed("Download worker stopped unexpectedly".into());

                            cx.notify();
                        });

                        break;
                    }

                    Err(mpsc::TryRecvError::Empty) => {}
                }

                let event = progress.lock().ok().map(|progress| progress.clone());

                if let Some(event) = event {
                    let result = this.update(cx, |this, cx| {
                        match event {
                            DownloadEvent::Progress { downloaded, total } => {
                                let unchanged = matches!(
                                    &this.updates.status,
                                    UpdateState::Downloading {
                                        downloaded: previous,
                                        total: previous_total,
                                        ..
                                    } if *previous == downloaded
                                        && *previous_total == total
                                );

                                if unchanged {
                                    return;
                                }

                                this.updates.status = UpdateState::Downloading {
                                    update: update.clone(),
                                    downloaded,
                                    total,
                                };
                            }

                            DownloadEvent::Verifying => {
                                if matches!(this.updates.status, UpdateState::Verifying { .. }) {
                                    return;
                                }

                                this.updates.status = UpdateState::Verifying {
                                    update: update.clone(),
                                };
                            }
                        }

                        cx.notify();
                    });

                    if result.is_err() {
                        break;
                    }
                }

                executor.timer(Duration::from_millis(100)).await;
            }
        }));

        cx.notify();
    }

    pub fn install_update(&mut self, cx: &mut Context<Self>) {
        use crate::{
            storage::{save_settings, save_workspace},
            updater::installer::launch_installer,
        };

        let UpdateState::ReadyToInstall {
            update,
            installer_path,
        } = &self.updates.status
        else {
            return;
        };

        let update = update.clone();
        let installer_path = installer_path.clone();

        if let Err(error) = save_workspace(&self.workspace) {
            self.updates.status = UpdateState::Failed(format!("Failed to save workspace: {error}"));

            cx.notify();
            return;
        }

        if let Err(error) = save_settings(&self.settings.settings) {
            self.updates.status = UpdateState::Failed(format!("Failed to save settings: {error}"));

            cx.notify();
            return;
        }

        self.updates.status = UpdateState::Installing;

        let executor = cx.background_executor().clone();

        self.updates.task = Some(cx.spawn(async move |this, cx| {
            let result = executor
                .spawn(async move { launch_installer(&update, &installer_path) })
                .await;

            let _ = this.update(cx, |this, cx| match result {
                Ok(()) => {
                    cx.quit();
                }

                Err(error) => {
                    this.updates.status = UpdateState::Failed(error);

                    cx.notify();
                }
            });
        }));

        cx.notify();
    }

    pub fn cancel_update_download(&mut self, cx: &mut Context<Self>) {
        if !matches!(
            self.updates.status,
            UpdateState::Downloading { .. } | UpdateState::Verifying { .. }
        ) {
            return;
        }

        self.updates.cancel();

        cx.notify();
    }
}
