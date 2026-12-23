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

    #[error("Failed to create Quick Look window")]
    QuickLookCreation,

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
    #[error("Editor is not active")]
    EditorInactive,

    #[error("Operation requires a text item")]
    NotTextItem,

    #[error("Invalid filename")]
    InvalidFilename,

    #[error("Filename contains invalid characters")]
    InvalidFilenameCharacters,

    #[error("Filename is reserved by Windows")]
    ReservedFilename,

    #[error("Filename exceeds the maximum length")]
    FilenameTooLong,

    #[error("Destination already exists")]
    RenameDestinationExists,
    #[error("Invalid thumbnail size")]
    InvalidThumbnailSize,

    #[error("Invalid thumbnail bitmap")]
    InvalidThumbnailBitmap,

    #[error("Thumbnail exceeds memory limit")]
    ThumbnailTooLarge,

    #[error("Failed to read bitmap metadata")]
    BitmapMetadata,

    #[error("Failed to create device context")]
    DeviceContextCreation,

    #[error("Failed to read bitmap pixels")]
    BitmapRead,

    #[error("Invalid thumbnail pixel buffer")]
    InvalidThumbnailBuffer,
    #[error("Quick Look owner is unavailable")]
    QuickLookOwnerUnavailable,

    #[error("Invalid application version: {0}")]
    InvalidAppVersion(#[source] semver::Error),

    #[error("Update request failed: {0}")]
    UpdateRequest(#[source] ureq::Error),

    #[error("Invalid release response: {0}")]
    InvalidReleaseResponse(#[source] ureq::Error),

    #[error("Invalid release version: {0}")]
    InvalidReleaseVersion(#[source] semver::Error),

    #[error("Release installer is missing")]
    MissingReleaseInstaller,

    #[error("Release checksum manifest is missing")]
    MissingReleaseChecksums,

    #[error("Release signature is missing")]
    MissingReleaseSignature,

    #[error("Invalid release asset size")]
    InvalidReleaseAssetSize,

    #[error("Invalid release signature size")]
    InvalidReleaseSignatureSize,

    #[error("Release contains duplicate assets")]
    DuplicateReleaseAsset,

    #[error("Invalid SHA-256 digest")]
    InvalidDigest,

    #[error("Duplicate checksum entry")]
    DuplicateChecksum,

    #[error("Required checksum entry is missing")]
    MissingChecksum,

    #[error("File checksum mismatch")]
    ChecksumMismatch,

    #[error("Invalid release public key format")]
    InvalidPublicKeyFormat,

    #[error("Invalid release public key length")]
    InvalidPublicKeyLength,

    #[error("Invalid release public key: {0}")]
    InvalidPublicKey(#[source] ed25519_dalek::SignatureError),

    #[error("Invalid release signature: {0}")]
    InvalidReleaseSignature(#[source] ed25519_dalek::SignatureError),

    #[error("Release signature verification failed: {0}")]
    SignatureVerificationFailed(#[source] ed25519_dalek::SignatureError),

    #[error("Invalid installer filename")]
    InvalidInstallerFilename,

    #[error("Invalid checksum manifest encoding: {0}")]
    InvalidChecksumManifest(#[source] std::str::Utf8Error),

    #[error("Untrusted release download URL")]
    InvalidDownloadUrl,

    #[error("Unexpected verification asset filename")]
    InvalidVerificationAssetName,

    #[error("Update download request failed: {0}")]
    DownloadRequest(#[source] ureq::Error),

    #[error("Update asset exceeds the permitted size")]
    DownloadSizeLimit,

    #[error("Incomplete download: expected {expected} bytes, received {received}")]
    IncompleteDownload { expected: u64, received: u64 },

    #[error("Download exceeds expected size: expected {expected} bytes, received {received}")]
    DownloadSizeExceeded { expected: u64, received: u64 },
    #[error("Update download worker disconnected")]
    DownloadWorkerDisconnected,

    #[error("Invalid application installation path")]
    InvalidInstallationPath,

    #[error("Automatic installation is unavailable in portable mode")]
    PortableInstallation,

    #[error("Cannot install an older or identical version")]
    InvalidUpdateVersion,

    #[error("Invalid installer directory")]
    InvalidInstallerDirectory,

    #[error("Failed to launch installer: {0}")]
    InstallerLaunch(#[source] std::io::Error),

    #[error("Failed to read cached update asset: {0}")]
    CachedUpdateRead(#[source] std::io::Error),

    #[error("Failed to decode seasonal image")]
    SeasonalImage(#[source] image::ImageError),

    #[error("Failed to create seasonal bitmap")]
    SeasonalBitmap,

    #[error("Failed to create seasonal device context")]
    SeasonalDeviceContext,

    #[error("{0}")]
    Other(String),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::SeasonalImage(_) => "E_SEASONAL_IMAGE",
            Self::SeasonalBitmap => "E_SEASONAL_BITMAP",
            Self::SeasonalDeviceContext => "E_SEASONAL_CONTEXT",
            Self::PortableInstallation => "E_INSTALL_PORTABLE",
            Self::InvalidUpdateVersion => "E_INSTALL_VERSION",
            Self::InvalidInstallerDirectory => "E_INSTALL_DIRECTORY",
            Self::InstallerLaunch(_) => "E_INSTALL_LAUNCH",
            Self::CachedUpdateRead(_) => "E_INSTALL_CACHE_READ",
            Self::InvalidInstallationPath => "E_INSTALL_PATH",
            Self::DownloadWorkerDisconnected => "E_DOWNLOAD_WORKER",
            Self::InvalidDownloadUrl => "E_DOWNLOAD_URL",
            Self::InvalidVerificationAssetName => "E_DOWNLOAD_ASSET_NAME",
            Self::DownloadRequest(_) => "E_DOWNLOAD_REQUEST",
            Self::DownloadSizeLimit => "E_DOWNLOAD_LIMIT",
            Self::IncompleteDownload { .. } => "E_DOWNLOAD_INCOMPLETE",
            Self::DownloadSizeExceeded { .. } => "E_DOWNLOAD_SIZE_EXCEEDED",
            Self::InvalidPublicKeyFormat => "E_PUBLIC_KEY_FORMAT",
            Self::InvalidPublicKeyLength => "E_PUBLIC_KEY_LENGTH",
            Self::InvalidPublicKey(_) => "E_PUBLIC_KEY_INVALID",
            Self::InvalidReleaseSignature(_) => "E_SIGNATURE_INVALID",
            Self::SignatureVerificationFailed(_) => "E_SIGNATURE_VERIFICATION",
            Self::InvalidInstallerFilename => "E_INSTALLER_FILENAME",
            Self::InvalidChecksumManifest(_) => "E_MANIFEST_INVALID",
            Self::InvalidDigest => "E_CHECKSUM_INVALID",
            Self::DuplicateChecksum => "E_CHECKSUM_DUPLICATE",
            Self::MissingChecksum => "E_CHECKSUM_MISSING",
            Self::ChecksumMismatch => "E_CHECKSUM_MISMATCH",
            Self::InvalidReleaseVersion(_) => "E_RELEASE_VERSION",
            Self::MissingReleaseInstaller => "E_RELEASE_INSTALLER",
            Self::MissingReleaseChecksums => "E_RELEASE_CHECKSUMS",
            Self::MissingReleaseSignature => "E_RELEASE_SIGNATURE",
            Self::InvalidReleaseAssetSize => "E_RELEASE_ASSET_SIZE",
            Self::InvalidReleaseSignatureSize => "E_RELEASE_SIGNATURE_SIZE",
            Self::DuplicateReleaseAsset => "E_RELEASE_DUPLICATE_ASSET",
            Self::InvalidAppVersion(_) => "E_UPDATE_VERSION",
            Self::UpdateRequest(_) => "E_UPDATE_REQUEST",
            Self::InvalidReleaseResponse(_) => "E_UPDATE_RESPONSE",
            Self::QuickLookOwnerUnavailable => "E_QUICK_LOOK_OWNER",
            Self::QuickLookCreation => "E_QUICK_LOOK_CREATE",
            Self::InvalidThumbnailSize => "E_THUMBNAIL_SIZE",
            Self::InvalidThumbnailBitmap => "E_THUMBNAIL_BITMAP",
            Self::ThumbnailTooLarge => "E_THUMBNAIL_LIMIT",
            Self::BitmapMetadata => "E_BITMAP_METADATA",
            Self::DeviceContextCreation => "E_GDI_CONTEXT",
            Self::BitmapRead => "E_BITMAP_READ",
            Self::InvalidThumbnailBuffer => "E_THUMBNAIL_BUFFER",
            Self::EditorInactive => "E_EDITOR_INACTIVE",
            Self::NotTextItem => "E_ITEM_NOT_TEXT",
            Self::InvalidFilename => "E_FILENAME_INVALID",
            Self::InvalidFilenameCharacters => "E_FILENAME_CHARACTERS",
            Self::ReservedFilename => "E_FILENAME_RESERVED",
            Self::FilenameTooLong => "E_FILENAME_LENGTH",
            Self::RenameDestinationExists => "E_RENAME_EXISTS",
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
            Self::SeasonalImage(_) | Self::SeasonalBitmap | Self::SeasonalDeviceContext => {
                "The seasonal decoration could not be displayed."
            }
            Self::PortableInstallation => {
                "Automatic installation is unavailable in portable mode. \
     Please update the application manually."
            }

            Self::InvalidUpdateVersion => "The update is not newer than the installed application.",

            Self::InvalidInstallerDirectory => "The downloaded installer location is invalid.",

            Self::InstallerLaunch(_) => {
                "The update installer could not be started. Please try again."
            }

            Self::CachedUpdateRead(_) => {
                "The downloaded update files could not be read. \
     Please download the update again."
            }
            Self::InvalidInstallationPath => {
                "The registered application installation path is invalid."
            }
            Self::DownloadWorkerDisconnected => {
                "The update download stopped unexpectedly. Please try again."
            }
            Self::InvalidDownloadUrl => "The update download location could not be trusted.",

            Self::InvalidVerificationAssetName => {
                "The release contains unexpected verification files."
            }

            Self::DownloadRequest(_) => "Unable to download the update. Please try again.",

            Self::DownloadSizeLimit => "The update exceeds the maximum permitted download size.",

            Self::IncompleteDownload { .. } => {
                "The update download was incomplete. Please try again."
            }

            Self::DownloadSizeExceeded { .. } => "The downloaded file exceeds its expected size.",
            Self::InvalidPublicKeyFormat
            | Self::InvalidPublicKeyLength
            | Self::InvalidPublicKey(_) => "The application's release verification key is invalid.",

            Self::InvalidReleaseSignature(_) => {
                "The downloaded release contains an invalid signature."
            }

            Self::SignatureVerificationFailed(_) => {
                "The authenticity of this update could not be verified. \
     Installation has been blocked for your security."
            }

            Self::InvalidInstallerFilename => "The downloaded installer has an invalid filename.",

            Self::InvalidChecksumManifest(_) => "The release checksum manifest is invalid.",
            Self::InvalidDigest => "The release contains an invalid checksum.",

            Self::DuplicateChecksum => "The release contains conflicting checksum entries.",

            Self::MissingChecksum => "The required file checksum is missing from the release.",

            Self::ChecksumMismatch => {
                "The downloaded file failed integrity verification. \
     Please download the update again."
            }
            Self::InvalidReleaseVersion(_) => "The release contains an invalid version.",

            Self::MissingReleaseInstaller => "The release does not contain a compatible installer.",

            Self::MissingReleaseChecksums | Self::MissingReleaseSignature => {
                "The release is missing required security verification files."
            }

            Self::InvalidReleaseAssetSize => "The release contains an invalid download asset.",

            Self::InvalidReleaseSignatureSize => "The release contains an invalid signature.",

            Self::DuplicateReleaseAsset => "The release contains conflicting download assets.",
            Self::InvalidAppVersion(_) => {
                "The installed application version could not be determined."
            }

            Self::UpdateRequest(_) => {
                "Unable to check for updates. Check your internet connection and try again."
            }

            Self::InvalidReleaseResponse(_) => "The update server returned an invalid response.",
            Self::QuickLookOwnerUnavailable => "The workspace is no longer available.",
            Self::InvalidThumbnailSize => "The requested thumbnail size is invalid.",
            Self::QuickLookCreation => "The preview window could not be opened.",
            Self::InvalidThumbnailBitmap => "Windows returned an invalid thumbnail.",

            Self::ThumbnailTooLarge => "The thumbnail exceeds the supported memory limit.",

            Self::BitmapMetadata
            | Self::DeviceContextCreation
            | Self::BitmapRead
            | Self::InvalidThumbnailBuffer => "The file preview could not be generated.",
            Self::EditorInactive => "The editor is no longer active.",

            Self::NotTextItem => "This operation is only available for text items.",

            Self::InvalidFilename => "Enter a valid filename without trailing spaces or periods.",

            Self::InvalidFilenameCharacters => {
                "The filename contains characters that Windows does not allow."
            }

            Self::ReservedFilename => "This filename is reserved by Windows.",

            Self::FilenameTooLong => "The filename exceeds the maximum supported length.",

            Self::RenameDestinationExists => "A file or folder with this name already exists.",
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
    pub fn requires_update_redownload(&self) -> bool {
        matches!(
            self,
            Self::CachedUpdateRead(_)
                | Self::InvalidInstallerFilename
                | Self::InvalidInstallerDirectory
                | Self::InvalidReleaseAssetSize
                | Self::InvalidReleaseSignatureSize
                | Self::InvalidReleaseSignature(_)
                | Self::SignatureVerificationFailed(_)
                | Self::InvalidChecksumManifest(_)
                | Self::InvalidDigest
                | Self::DuplicateChecksum
                | Self::MissingChecksum
                | Self::ChecksumMismatch
                | Self::DownloadSizeLimit
                | Self::DownloadSizeExceeded { .. }
                | Self::IncompleteDownload { .. }
        )
    }
}
