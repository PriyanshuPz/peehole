mod app_error;
mod reporting;

pub use app_error::{AppError, AppResult};
pub use reporting::{report_error, report_fatal_error, report_fatal_error_with_title};
