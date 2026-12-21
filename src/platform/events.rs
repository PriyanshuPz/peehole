use std::sync::{
    Mutex,
    mpsc::{self, Receiver, Sender},
};

use crate::platform::drag_n_drop::DropContent;

pub enum NativeEvent {
    HotkeyOpened,
    HotkeyHidden,
    Drop(DropContent),
}

static EVENT_SENDER: Mutex<Option<Sender<NativeEvent>>> = Mutex::new(None);

pub fn init() -> Receiver<NativeEvent> {
    let (sender, receiver) = mpsc::channel();

    *EVENT_SENDER.lock().unwrap() = Some(sender);

    receiver
}

pub fn emit(event: NativeEvent) {
    if let Ok(sender) = EVENT_SENDER.lock() {
        if let Some(sender) = sender.as_ref() {
            let _ = sender.send(event);
        }
    }
}

pub fn shutdown() {
    if let Ok(mut sender) = EVENT_SENDER.lock() {
        *sender = None;
    }
}
