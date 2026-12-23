use std::time::{Duration, Instant};

use gpui::Window;

use crate::{error::AppResult, platform::window::get_hwnd};

use super::{registration::HatRegistration, season::is_christmas_season};

pub struct ChristmasState {
    available: bool,
    enabled: bool,
    snowfall_started: Option<Instant>,
    registration: Option<HatRegistration>,
}

impl Default for ChristmasState {
    fn default() -> Self {
        Self {
            available: is_christmas_season(),
            snowfall_started: None,
            enabled: true,
            registration: None,
        }
    }
}

impl ChristmasState {
    pub fn init(&mut self, window: &Window) -> AppResult<()> {
        if !self.is_available() || self.registration.is_some() {
            return Ok(());
        }

        let hwnd = get_hwnd(window)?;

        self.registration = Some(HatRegistration::new(hwnd)?);

        tracing::debug!("Christmas Easter egg initialized");

        Ok(())
    }

    pub fn is_available(&self) -> bool {
        self.available && self.enabled
    }

    pub fn is_snowing(&self) -> bool {
        self.is_available() && self.snowfall_started.is_some()
    }

    pub fn set_enabled(&mut self, enabled: bool, window: &Window) -> AppResult<()> {
        self.enabled = enabled;

        if !enabled {
            self.shutdown();
            return Ok(());
        }

        self.init(window)
    }

    pub fn toggle_snowfall(&mut self) -> bool {
        if !self.is_available() {
            return false;
        }

        if self.is_snowing() {
            self.stop_snowfall();
        } else {
            self.snowfall_started = Some(Instant::now());
        }

        self.is_snowing()
    }

    pub fn shutdown(&mut self) {
        self.stop_snowfall();
        self.registration.take();
    }
    pub fn is_initialized(&self) -> bool {
        self.registration.is_some()
    }

    pub fn stop_snowfall(&mut self) {
        self.snowfall_started = None;
    }

    pub fn elapsed(&self) -> Duration {
        self.snowfall_started
            .map(|started| started.elapsed())
            .unwrap_or_default()
    }
}
