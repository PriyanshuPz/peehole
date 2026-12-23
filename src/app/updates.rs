use gpui::Context;

use std::{
    sync::{Arc, Mutex, atomic::Ordering, mpsc},
    thread,
    time::Duration,
};

use crate::{
    app::state::PeeHole,
    error::{AppError, AppResult, report_error},
    storage::{save_settings, save_workspace},
    updater::{
        client::check_for_updates,
        download::{DownloadEvent, download_installer},
        installation::detect_installation,
        installer::launch_installer,
        state::UpdateState,
    },
};

const REPOSITORY_URL: &str = "https://github.com/priyanshupz/peehole";

const RELEASES_URL: &str = "https://github.com/priyanshupz/peehole/releases";

const BUG_REPORT_URL: &str =
    "https://github.com/priyanshupz/peehole/issues/new?template=bug_report.yml";

const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

impl PeeHole {
    pub fn check_updates(&mut self, cx: &mut Context<Self>) {
        if !self.updates.status.can_check() {
            return;
        }

        let channel = self.settings.updates.channel;

        let previous = std::mem::replace(&mut self.updates.status, UpdateState::Checking);

        tracing::debug!(channel = channel.label(), "Starting update check");

        let executor = cx.background_executor().clone();

        self.updates.task = Some(cx.spawn(async move |this, cx| {
            let result = executor
                .spawn(async move { check_for_updates(channel) })
                .await;

            let result = this.update(cx, |this, cx| {
                // Ignore results belonging to a channel
                // that is no longer selected.
                if this.settings.updates.channel != channel {
                    this.updates.status = UpdateState::Idle;

                    tracing::debug!("Discarding outdated update check");

                    cx.notify();
                    return;
                }

                match result {
                    Ok(Some(update)) => {
                        this.updates.status = UpdateState::Available(update);
                    }

                    Ok(None) => {
                        this.updates.status = UpdateState::UpToDate;
                    }

                    Err(error) => {
                        this.updates.status = previous;

                        this.handle_error_with_title(
                            "updater.check",
                            "Failed to check for updates",
                            &error,
                            cx,
                        );
                    }
                }

                cx.notify();
            });

            if result.is_err() {
                tracing::trace!("Update check owner no longer available");
            }
        }));

        cx.notify();
    }

    pub fn init_updates(&mut self, cx: &mut Context<Self>) {
        match detect_installation() {
            Ok(installation) => {
                tracing::debug!(
                    portable = matches!(
                        installation,
                        crate::updater::installation::InstallationType::Portable
                    ),
                    "Updater installation type initialized"
                );

                self.updates.installation = Some(installation);
            }

            Err(error) => {
                self.updates.installation = None;

                self.handle_error_with_title(
                    "updater.installation.detect",
                    "Failed to detect installation type",
                    &error,
                    cx,
                );
            }
        }

        if self.settings.updates.automatic_check {
            tracing::debug!("Automatic update check enabled");

            self.check_updates(cx);
        }

        cx.notify();
    }

    pub(crate) fn open_update_url(
        &mut self,
        url: &str,
        operation: &'static str,
        title: &'static str,
        cx: &mut Context<Self>,
    ) {
        let result: AppResult<()> = open::that_detached(url).map_err(AppError::from);

        match result {
            Ok(()) => {
                tracing::debug!(operation, "External link opened");
            }

            Err(error) => {
                self.handle_error_with_title(operation, title, &error, cx);
            }
        }
    }

    pub fn open_release_notes(&mut self, cx: &mut Context<Self>) {
        let url = self
            .updates
            .status
            .available()
            .map(|update| update.release_url.clone())
            .unwrap_or_else(|| RELEASES_URL.into());

        self.open_update_url(
            &url,
            "updater.release_notes",
            "Failed to open release notes",
            cx,
        );
    }

    pub fn open_repository(&mut self, cx: &mut Context<Self>) {
        self.open_update_url(
            REPOSITORY_URL,
            "updater.repository",
            "Failed to open repository",
            cx,
        );
    }

    pub fn report_bug(&mut self, cx: &mut Context<Self>) {
        self.open_update_url(
            BUG_REPORT_URL,
            "updater.report_bug",
            "Failed to open bug report",
            cx,
        );
    }

    pub fn download_update(&mut self, cx: &mut Context<Self>) {
        let UpdateState::Available(update) = &self.updates.status else {
            return;
        };

        let update = update.clone();
        let total = update.installer.size;

        let cancellation = self.updates.begin_download();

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
        let worker_cancellation = cancellation.clone();

        let worker = thread::Builder::new()
            .name("peehole-updater".into())
            .spawn(move || {
                let result = download_installer(&worker_update, &worker_cancellation, |event| {
                    // Progress is advisory. Recover the
                    // snapshot if the mutex was poisoned.
                    let mut progress = worker_progress.lock().unwrap_or_else(|error| {
                        tracing::warn!("Recovering download progress mutex");

                        worker_progress.clear_poison();

                        error.into_inner()
                    });

                    *progress = event;
                });

                if let Err(error) = result_tx.send(result) {
                    match error.0 {
                        Ok(_) => {
                            tracing::debug!(
                                "Download receiver unavailable; \
                                verified installer retained in cache"
                            );
                        }

                        Err(error) => {
                            report_error("updater.download.orphaned", &error);
                        }
                    }
                }
            });

        if let Err(error) = worker {
            self.updates.finish_download();

            self.updates.status = UpdateState::Available(update);

            self.handle_error_with_title(
                "updater.download.spawn",
                "Failed to start update download",
                &AppError::from(error),
                cx,
            );

            cx.notify();
            return;
        }

        let executor = cx.background_executor().clone();

        self.updates.task = Some(cx.spawn(async move |this, cx| {
            loop {
                match result_rx.try_recv() {
                    Ok(result) => {
                        let result = this.update(cx, |this, cx| {
                            this.updates.finish_download();

                            match result {
                                Ok(installer_path) => {
                                    this.updates.status = UpdateState::ReadyToInstall {
                                        update: update.clone(),
                                        installer_path,
                                    };

                                    this.toast_success("Update ready to install", cx);
                                }

                                Err(AppError::Cancelled) => {
                                    this.updates.status = UpdateState::Available(update.clone());

                                    tracing::debug!("Update download cancelled");
                                }

                                Err(error) => {
                                    this.updates.status = UpdateState::Available(update.clone());

                                    this.handle_error_with_title(
                                        "updater.download",
                                        "Failed to download update",
                                        &error,
                                        cx,
                                    );
                                }
                            }

                            cx.notify();
                        });

                        if result.is_err() {
                            tracing::trace!("Download owner no longer available");
                        }

                        break;
                    }

                    Err(mpsc::TryRecvError::Disconnected) => {
                        let result = this.update(cx, |this, cx| {
                            this.updates.finish_download();
                            this.updates.status = UpdateState::Available(update.clone());

                            this.handle_error_with_title(
                                "updater.download.worker",
                                "Update download interrupted",
                                &AppError::DownloadWorkerDisconnected,
                                cx,
                            );

                            cx.notify();
                        });

                        if result.is_err() {
                            report_error(
                                "updater.download.worker",
                                &AppError::DownloadWorkerDisconnected,
                            );
                        }

                        break;
                    }

                    Err(mpsc::TryRecvError::Empty) => {}
                }

                let event = {
                    let snapshot = progress.lock().unwrap_or_else(|error| {
                        tracing::warn!("Recovering download progress mutex");

                        progress.clear_poison();

                        error.into_inner()
                    });

                    snapshot.clone()
                };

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
                    cancellation.store(true, Ordering::Relaxed);

                    tracing::debug!("Cancelling download because owner is unavailable");

                    break;
                }

                executor.timer(PROGRESS_INTERVAL).await;
            }
        }));

        cx.notify();
    }

    pub fn install_update(&mut self, cx: &mut Context<Self>) {
        let UpdateState::ReadyToInstall {
            update,
            installer_path,
        } = &self.updates.status
        else {
            return;
        };

        let update = update.clone();
        let installer_path = installer_path.clone();

        // Never start installation if application data
        // could not be persisted.
        if let Err(error) = save_workspace(&self.workspace) {
            self.handle_error_with_title(
                "updater.install.save_workspace",
                "Failed to save workspace",
                &error,
                cx,
            );

            return;
        }

        if let Err(error) = save_settings(&self.settings.settings) {
            self.handle_error_with_title(
                "updater.install.save_settings",
                "Failed to save settings",
                &error,
                cx,
            );

            return;
        }

        tracing::info!(
            version = %update.version,
            "Preparing application installation"
        );

        self.updates.status = UpdateState::Installing;

        let executor = cx.background_executor().clone();

        let worker_update = update.clone();
        let worker_path = installer_path.clone();

        self.updates.task = Some(cx.spawn(async move |this, cx| {
            let result = executor
                .spawn(async move { launch_installer(&worker_update, &worker_path) })
                .await;

            let result = this.update(cx, |this, cx| match result {
                Ok(()) => {
                    tracing::info!(
                        version = %update.version,
                        "Installer launched; shutting down application"
                    );

                    cx.quit();
                }

                Err(error) => {
                    if matches!(&error, AppError::InvalidUpdateVersion) {
                        this.updates.status = UpdateState::Idle;
                    } else if error.requires_update_redownload() {
                        tracing::warn!(
                            version = %update.version,
                            code = error.code(),
                            "Cached update rejected; another download required"
                        );

                        this.updates.status = UpdateState::Available(update);
                    } else {
                        this.updates.status = UpdateState::ReadyToInstall {
                            update,
                            installer_path,
                        };
                    }

                    this.handle_error_with_title(
                        "updater.install",
                        "Failed to install update",
                        &error,
                        cx,
                    );

                    cx.notify();
                }
            });

            if result.is_err() {
                tracing::debug!("Installation result owner unavailable");
            }
        }));

        cx.notify();
    }

    pub fn cancel_update_download(&mut self, cx: &mut Context<Self>) {
        if !self.updates.can_cancel() {
            return;
        }

        if self.updates.cancel() {
            tracing::debug!("Update download cancellation requested");

            cx.notify();
        }
    }
}
