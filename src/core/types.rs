use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Format a `SystemTime` as a UTC timestamp (`YYYY-MM-DD HH:MM` or `YYYY-MM-DD HH:MM:SS UTC`).
pub fn format_utc_datetime(time: SystemTime, include_seconds: bool) -> String {
    let secs = time
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    let second = rem % 60;

    // Howard Hinnant's civil-from-days algorithm
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };

    if include_seconds {
        format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} UTC")
    } else {
        format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupMode {
    Secure,
    Complete,
}

impl BackupMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            BackupMode::Secure => "secure",
            BackupMode::Complete => "complete",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecurityLevel {
    Low,
    Medium,
    High,
}

impl SecurityLevel {
    pub fn color(&self) -> ratatui::style::Color {
        match self {
            SecurityLevel::Low => ratatui::style::Color::Green,
            SecurityLevel::Medium => ratatui::style::Color::Yellow,
            SecurityLevel::High => ratatui::style::Color::Red,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BackupItem {
    pub name: String,
    pub path: PathBuf,
    pub category: String,
    pub description: String,
    pub security_level: SecurityLevel,
    pub warning: Option<String>,
    pub selected: bool,
    pub exists: bool,
    pub size: Option<u64>,
}

impl BackupItem {
    pub fn new(name: String, path: PathBuf, category: String, description: String) -> Self {
        Self {
            name,
            path,
            category,
            description,
            security_level: SecurityLevel::Low,
            warning: None,
            selected: false,
            exists: false,
            size: None,
        }
    }

    pub fn with_security_level(mut self, level: SecurityLevel) -> Self {
        self.security_level = level;
        self
    }

    pub fn with_warning(mut self, warning: String) -> Self {
        self.warning = Some(warning);
        self
    }
}

#[derive(Debug, Clone)]
pub struct BackupProgress {
    pub current_item: String,
    pub items_completed: usize,
    pub total_items: usize,
    pub bytes_processed: u64,
    pub total_bytes: u64,
    pub start_time: SystemTime,
    pub estimated_completion: Option<SystemTime>,
    pub status: ProgressStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProgressStatus {
    Preparing,
    Processing,
    Compressing,
    Encrypting,
    Finalizing,
    Completed,
    Failed(String),
}

impl ProgressStatus {
    pub fn as_str(&self) -> &str {
        match self {
            ProgressStatus::Preparing => "Preparing",
            ProgressStatus::Processing => "Processing",
            ProgressStatus::Compressing => "Compressing", 
            ProgressStatus::Encrypting => "Encrypting",
            ProgressStatus::Finalizing => "Finalizing",
            ProgressStatus::Completed => "Completed",
            ProgressStatus::Failed(_) => "Failed",
        }
    }

    pub fn color(&self) -> ratatui::style::Color {
        match self {
            ProgressStatus::Preparing | ProgressStatus::Processing 
            | ProgressStatus::Compressing | ProgressStatus::Encrypting 
            | ProgressStatus::Finalizing => ratatui::style::Color::Blue,
            ProgressStatus::Completed => ratatui::style::Color::Green,
            ProgressStatus::Failed(_) => ratatui::style::Color::Red,
        }
    }
}

impl Default for BackupProgress {
    fn default() -> Self {
        Self {
            current_item: String::new(),
            items_completed: 0,
            total_items: 0,
            bytes_processed: 0,
            total_bytes: 0,
            start_time: SystemTime::now(),
            estimated_completion: None,
            status: ProgressStatus::Preparing,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ArchiveInfo {
    pub path: PathBuf,
    pub name: String,
    pub created: SystemTime,
    pub size: u64,
    pub mode: BackupMode,
    pub encrypted: bool,
    pub description: String,
    pub items: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct RestoreItem {
    pub name: String,
    pub original_path: PathBuf,
    pub restore_path: PathBuf,
    pub size: u64,
    pub selected: bool,
    pub conflicts: bool,
}

#[derive(Debug, Clone)]
pub struct RestoreProgress {
    pub current_item: String,
    pub items_completed: usize,
    pub total_items: usize,
    pub bytes_processed: u64,
    pub total_bytes: u64,
    pub start_time: SystemTime,
    pub status: ProgressStatus,
    pub conflicts_resolved: usize,
}

impl Default for RestoreProgress {
    fn default() -> Self {
        Self {
            current_item: String::new(),
            items_completed: 0,
            total_items: 0,
            bytes_processed: 0,
            total_bytes: 0,
            start_time: SystemTime::now(),
            status: ProgressStatus::Preparing,
            conflicts_resolved: 0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub success: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub total_size: u64,
    pub missing_items: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_format_utc_datetime() {
        assert_eq!(
            format_utc_datetime(UNIX_EPOCH, true),
            "1970-01-01 00:00:00 UTC"
        );
        // 2024-02-29 12:34:56 UTC (leap day) = 1709210096
        let leap = UNIX_EPOCH + Duration::from_secs(1_709_210_096);
        assert_eq!(format_utc_datetime(leap, true), "2024-02-29 12:34:56 UTC");
        assert_eq!(format_utc_datetime(leap, false), "2024-02-29 12:34");
    }
}