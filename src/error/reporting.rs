use crate::error::AppError;

pub fn report_error(operation: &'static str, error: &AppError) {
    match error {
        AppError::Cancelled => {
            tracing::debug!(operation, "Operation cancelled");
        }

        AppError::Validation(_) => {
            tracing::debug!(operation, code = error.code(), "Input validation failed");
        }

        AppError::Io(source) => {
            tracing::error!(
                operation,
                code = error.code(),
                kind = ?source.kind(),
                os_code = ?source.raw_os_error(),
                "File system operation failed"
            );
        }

        AppError::Windows(source) => {
            tracing::error!(
                operation,
                code = error.code(),
                hresult = ?source.code(),
                "Windows operation failed"
            );
        }

        AppError::Serialization(source) => {
            tracing::error!(
                operation,
                code = error.code(),
                line = source.line(),
                column = source.column(),
                category = ?source.classify(),
                "Serialization failed"
            );
        }

        _ => {
            tracing::error!(operation, code = error.code(), "Operation failed");
        }
    }
}

pub fn report_fatal_error(operation: &'static str, error: &AppError) {
    report_error(operation, error);

    crate::platform::dialog::show_fatal_error(&format!(
        "{}\n\nError code: {}\n\n\
             Check the application logs for more information.",
        error.user_message(),
        error.code(),
    ));
}

pub fn report_fatal_error_with_title(operation: &'static str, title: &str, error: &AppError) {
    report_error(operation, error);

    crate::platform::dialog::show_fatal_error(&format!(
        "{}\n\n{}\n\n\
             Error code: {}\n\n\
             Check the application logs for more information.",
        title,
        error.user_message(),
        error.code(),
    ));
}

// pub trait ResultExt<T> {
//     fn report(self, operation: &'static str) -> Result<T, AppError>;
// }

// impl<T> ResultExt<T> for Result<T, AppError> {
//     fn report(self, operation: &'static str) -> Result<T, AppError> {
//         self.inspect_err(|error| {
//             report_error(operation, error);
//         })
//     }
// }
