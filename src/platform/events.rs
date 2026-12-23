use std::sync::{
    Mutex,
    mpsc::{self, Receiver, Sender},
};

use crate::{
    error::{AppError, AppResult, report_error},
    platform::drag_n_drop::DropContent,
};

pub enum NativeEvent {
    HotkeyOpened,
    HotkeyHidden,
    ChristmasHatClicked,
    Drop(DropContent),
    Error {
        operation: &'static str,
        title: &'static str,
        error: AppError,
    },
}

impl NativeEvent {
    fn name(&self) -> &'static str {
        match self {
            Self::ChristmasHatClicked => "christmas_hat_clicked",
            Self::HotkeyOpened => "hotkey.opened",
            Self::HotkeyHidden => "hotkey.hidden",
            Self::Drop(_) => "drag.drop",
            Self::Error { .. } => "error",
        }
    }
}

static EVENT_SENDER: Mutex<Option<Sender<NativeEvent>>> = Mutex::new(None);

pub fn init() -> AppResult<Receiver<NativeEvent>> {
    let mut state = EVENT_SENDER
        .lock()
        .map_err(|_| AppError::NativeEventStateUnavailable)?;

    if state.is_some() {
        tracing::warn!("Replacing existing native event channel");
    }

    let (sender, receiver) = mpsc::channel();

    *state = Some(sender);

    tracing::debug!("Native event channel initialized");

    Ok(receiver)
}

fn try_emit(event: NativeEvent) -> Result<(), (AppError, NativeEvent)> {
    let sender = match EVENT_SENDER.lock() {
        Ok(state) => match state.as_ref() {
            Some(sender) => sender.clone(),

            None => {
                return Err((AppError::NativeEventChannelUnavailable, event));
            }
        },

        Err(_) => {
            return Err((AppError::NativeEventStateUnavailable, event));
        }
    };

    sender
        .send(event)
        .map_err(|error| (AppError::NativeEventDisconnected, error.0))
}

pub fn emit(event: NativeEvent) {
    let event_name = event.name();

    if let Err((delivery_error, event)) = try_emit(event) {
        tracing::warn!(
            event = event_name,
            code = delivery_error.code(),
            "Failed to deliver native event"
        );

        // Preserve the original error when the UI is unavailable.
        if let NativeEvent::Error {
            operation, error, ..
        } = event
        {
            report_error(operation, &error);
        }
    }
}

pub fn emit_error(operation: &'static str, title: &'static str, error: AppError) {
    if error.is_cancelled() {
        tracing::debug!(operation, "Native operation cancelled");

        return;
    }

    emit(NativeEvent::Error {
        operation,
        title,
        error,
    });
}

pub fn shutdown() {
    match EVENT_SENDER.lock() {
        Ok(mut state) => {
            state.take();

            tracing::debug!("Native event channel shut down");
        }

        Err(_) => {
            report_error(
                "native.events.shutdown",
                &AppError::NativeEventStateUnavailable,
            );
        }
    }
}
