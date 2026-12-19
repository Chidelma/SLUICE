use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CivilTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl CivilTime {
    const SECONDS_PER_DAY: u64 = 86_400;
    const SECONDS_PER_HOUR: u64 = 3_600;
    const SECONDS_PER_MINUTE: u64 = 60;
    const DAYS_TO_ERA_START: i64 = 719_468;
    const DAYS_PER_ERA: i64 = 146_097;

    pub fn of(time: SystemTime) -> Self {
        let seconds = time
            .duration_since(UNIX_EPOCH)
            .map(|since| since.as_secs())
            .unwrap_or_default();
        let (year, month, day) = Self::civil_date(seconds / Self::SECONDS_PER_DAY);
        let clock = seconds % Self::SECONDS_PER_DAY;
        Self {
            year,
            month,
            day,
            hour: (clock / Self::SECONDS_PER_HOUR) as u8,
            minute: (clock % Self::SECONDS_PER_HOUR / Self::SECONDS_PER_MINUTE) as u8,
            second: (clock % Self::SECONDS_PER_MINUTE) as u8,
        }
    }

    pub fn iso(&self) -> String {
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.000Z",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }

    fn civil_date(days: u64) -> (u16, u8, u8) {
        let shifted = days as i64 + Self::DAYS_TO_ERA_START;
        let era = shifted / Self::DAYS_PER_ERA;
        let day_of_era = shifted - era * Self::DAYS_PER_ERA;
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_index = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * month_index + 2) / 5 + 1;
        let month = (month_index + 2) % 12 + 1;
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        (year as u16, month as u8, day as u8)
    }
}
