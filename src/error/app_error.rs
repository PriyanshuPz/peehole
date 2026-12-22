use std::io;

use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Failed to initialize application window")]
    WindowInitialization,
    #[error("Unexpected native drag result")]
    UnexpectedDragResult,
    #[error("Invalid native data medium")]
    InvalidDataMedium,

    #[error("Invalid native drop data")]
    InvalidDropData,

    #[error("Native data exceeds supported size")]
    NativeDataTooLarge,

    #[error("Native data contains an embedded null character")]
    InvalidNativeString,

    #[error("Failed to create application window")]
    WindowCreation,
    #[error("System tray is unavailable")]
    TrayUnavailable,

    #[error("No accessible files are available to drag")]
    NoDraggableFiles,

    #[error("Failed to register native drop target")]
    DropTargetRegistration,

    #[error("Failed to restore previous global shortcut")]
    HotkeyRestore,

    #[error("Failed to query window pin state")]
    WindowPinQuery,

    #[error("Failed to change window pin state")]
    WindowPinChange,
    #[error("File system operation failed")]
    Io(#[from] io::Error),
    #[error("Failed to acquire native window handle")]
    WindowHandleUnavailable,

    #[error("Failed to subclass native window")]
    WindowSubclass,

    #[error("Failed to register system tray icon")]
    TrayRegistration,

    #[error("Failed to remove system tray icon")]
    TrayRemoval,

    #[error("Unsupported native window handle")]
    UnsupportedWindowHandle,
    #[error("Application data could not be processed")]
    Serialization(#[from] serde_json::Error),
    #[error("Native drag state is unavailable")]
    DragStateUnavailable,

    #[error("Another native drag is already pending or active")]
    DragBusy,
    #[error("Windows operation failed")]
    Windows(#[from] windows::core::Error),

    #[error("Invalid input: {0}")]
    Validation(String),

    #[error("The requested resource no longer exists")]
    NotFound,

    #[error("Application directory is unavailable")]
    DirectoryUnavailable,

    #[error("Operation is unavailable")]
    Unavailable,

    #[error("Operation was cancelled")]
    Cancelled,
    #[error("Operation requires a file item")]
    NotFileItem,

    #[error("Referenced file no longer exists")]
    FileMissing,
    #[error("Native event channel state is unavailable")]
    NativeEventStateUnavailable,

    #[error("Native event channel is not initialized")]
    NativeEventChannelUnavailable,

    #[error("Native event receiver is disconnected")]
    NativeEventDisconnected,

    #[error("{0}")]
    Other(String),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotFileItem => "E_ITEM_NOT_FILE",
            Self::FileMissing => "E_FILE_MISSING",
            Self::NativeEventStateUnavailable => "E_EVENT_STATE",
            Self::NativeEventChannelUnavailable => "E_EVENT_CHANNEL",
            Self::NativeEventDisconnected => "E_EVENT_DISCONNECTED",
            Self::InvalidDataMedium => "E_NATIVE_MEDIUM",
            Self::InvalidDropData => "E_DROP_DATA",
            Self::NativeDataTooLarge => "E_NATIVE_DATA_SIZE",
            Self::InvalidNativeString => "E_NATIVE_STRING",
            Self::UnexpectedDragResult => "E_DRAG_RESULT",
            Self::DragStateUnavailable => "E_DRAG_STATE",
            Self::DragBusy => "E_DRAG_BUSY",
            Self::NoDraggableFiles => "E_DRAG_NO_FILES",
            Self::DropTargetRegistration => "E_DROP_REGISTER",
            Self::WindowSubclass => "E_WINDOW_SUBCLASS",
            Self::TrayRegistration => "E_TRAY_REGISTER",
            Self::TrayRemoval => "E_TRAY_REMOVE",
            Self::WindowHandleUnavailable => "E_WINDOW_HANDLE",
            Self::UnsupportedWindowHandle => "E_WINDOW_HANDLE_UNSUPPORTED",
            Self::TrayUnavailable => "E_TRAY_UNAVAILABLE",
            Self::HotkeyRestore => "E_HOTKEY_RESTORE",
            Self::WindowPinQuery => "E_WINDOW_PIN_QUERY",
            Self::WindowPinChange => "E_WINDOW_PIN_CHANGE",
            Self::WindowInitialization => "E_WINDOW_INIT",
            Self::WindowCreation => "E_WINDOW_CREATE",
            Self::Io(_) => "E_IO",
            Self::Serialization(_) => "E_SERIALIZATION",
            Self::Windows(_) => "E_WINDOWS",
            Self::Validation(_) => "E_VALIDATION",
            Self::NotFound => "E_NOT_FOUND",
            Self::DirectoryUnavailable => "E_DIRECTORY",
            Self::Unavailable => "E_UNAVAILABLE",
            Self::Cancelled => "E_CANCELLED",
            Self::Other(_) => "E_UNKNOWN",
        }
    }

    pub fn user_message(&self) -> &str {
        match self {
            Self::NotFileItem => "This operation is only available for files and folders.",

            Self::FileMissing => "The original file or folder no longer exists.",
            Self::NativeEventStateUnavailable => "Native event processing is unavailable.",

            Self::NativeEventChannelUnavailable => {
                "Native event processing has not been initialized."
            }

            Self::NativeEventDisconnected => {
                "Communication with native Windows components was interrupted."
            }
            Self::InvalidDataMedium => "The transferred data uses an unsupported format.",

            Self::InvalidDropData => "The transferred data could not be read.",

            Self::NativeDataTooLarge => "The transferred data is too large.",

            Self::InvalidNativeString => "The transferred content contains invalid characters.",
            Self::UnexpectedDragResult => "The drag operation returned an unexpected result.",
            Self::DragStateUnavailable => "Drag and drop is temporarily unavailable.",

            Self::DragBusy => "Another drag operation is already in progress.",
            Self::WindowSubclass => "Could not initialize native window integration.",
            Self::NoDraggableFiles => "The selected files are missing or inaccessible.",

            Self::DropTargetRegistration => "Could not enable drag and drop.",
            Self::TrayRegistration => "Could not register the system tray icon.",

            Self::TrayRemoval => "Could not remove the system tray icon.",
            Self::WindowHandleUnavailable => "Could not access the application window.",

            Self::UnsupportedWindowHandle => "The native window type is unsupported.",
            Self::WindowInitialization => "PeeHole could not initialize its window.",
            Self::TrayUnavailable => "The system tray is unavailable.",

            Self::HotkeyRestore => "The previous shortcut could not be restored.",

            Self::WindowPinQuery => "Could not determine the window pin state.",

            Self::WindowPinChange => "Could not change the window pin state.",
            Self::WindowCreation => "PeeHole could not create its window.",
            Self::Io(error) => match error.kind() {
                io::ErrorKind::PermissionDenied => "Permission denied.",
                io::ErrorKind::NotFound => "The requested file could not be found.",
                io::ErrorKind::AlreadyExists => "A file with this name already exists.",
                _ => "A file operation failed.",
            },

            Self::Serialization(_) => "Application data could not be processed.",

            Self::Windows(error) => match error.code().0 as u32 {
                0x80070581 => "This shortcut is already registered by another application.",

                0x8007058B => "The shortcut is not currently registered.",

                0x80070005 => "Windows denied access to this operation.",

                0x80070006 => "The native window handle is no longer valid.",

                _ => "A Windows operation failed.",
            },
            Self::Validation(message) => message,

            Self::NotFound => "The requested resource no longer exists.",

            Self::DirectoryUnavailable => "The application data directory is unavailable.",

            Self::Unavailable => "This operation is currently unavailable.",

            Self::Cancelled => "Operation cancelled.",

            Self::Other(_) => "An unexpected error occurred.",
        }
    }

    pub fn is_cancelled(&self) -> bool {
        matches!(self, Self::Cancelled)
    }
}
