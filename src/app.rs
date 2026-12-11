use crate::calendar::{
    self, BS_EPOCH_YEAR, NepaliDate, get_days_in_month, month_ad_range, month_start_weekday,
};
use crate::config::Config;
use crate::theme::Theme;
use crate::{log, theme};
use chrono::{Datelike, Local};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;

    fn test_app() -> App {
        App::new_test("catppuccin-mocha")
    }

    #[test]
    fn test_ad_dates_in_cells() {
        let app = test_app();
        let has_ad_dates =
            app.calendar_rows.iter().flat_map(|r| &r.cells).any(|c| c.ad_day > 0 && c.ad_day <= 31);
        assert!(has_ad_dates);
    }

    #[test]
    fn test_initial_state() {
        let app = test_app();
        assert!(!app.should_quit);
        assert_eq!(app.mode, AppMode::Normal);
        assert_eq!(app.view_year, 2081);
        assert_eq!(app.view_month, 1);
    }

    #[test]
    fn test_navigate_next() {
        let mut app = test_app();
        app.navigate_next();
        assert_eq!(app.view_month, 2);
        assert_eq!(app.view_year, 2081);
    }

    #[test]
    fn test_navigate_next_year_wrap() {
        let mut app = test_app();
        app.view_month = 12;
        app.build_view();
        app.navigate_next();
        assert_eq!(app.view_month, 1);
        assert_eq!(app.view_year, 2082);
    }

    #[test]
    fn test_navigate_prev() {
        let mut app = test_app();
        app.view_month = 3;
        app.build_view();
        app.navigate_prev();
        assert_eq!(app.view_month, 2);
    }

    #[test]
    fn test_navigate_prev_year_wrap() {
        let mut app = test_app();
        app.view_month = 1;
        app.build_view();
        app.navigate_prev();
        assert_eq!(app.view_month, 12);
        assert_eq!(app.view_year, 2080);
    }

    #[test]
    fn test_navigate_year_next() {
        let mut app = test_app();
        app.navigate_year_next();
        assert_eq!(app.view_year, 2082);
        assert_eq!(app.view_month, 1);
    }

    #[test]
    fn test_navigate_year_prev() {
        let mut app = test_app();
        app.navigate_year_prev();
        assert_eq!(app.view_year, 2080);
        assert_eq!(app.view_month, 1);
    }

    #[test]
    fn test_build_view_creates_rows() {
        let app = test_app();
        assert!(!app.calendar_rows.is_empty());
        assert!(app.calendar_rows.len() >= 5);
        assert!(app.calendar_rows.len() <= 6);
        assert!(app.calendar_rows.iter().all(|r| r.cells.len() == 7));
    }

    #[test]
    fn test_build_view_fills_adjacent_month_days() {
        let app = test_app();
        let cells: Vec<_> = app.calendar_rows.iter().flat_map(|r| &r.cells).collect();
        assert!(cells.iter().all(|c| c.day > 0), "adjacent days should fill every cell");
        assert!(cells.iter().any(|c| c.adjacent));
        assert!(cells.iter().any(|c| !c.adjacent));

        let first = cells[0];
        assert!(first.adjacent);
        assert_eq!((first.year, first.month), (2080, 12));
    }

    #[test]
    fn test_build_view_at_calendar_edges() {
        let mut app = test_app();

        app.view_year = BS_EPOCH_YEAR;
        app.view_month = 1;
        app.build_view();
        let cells: Vec<_> = app.calendar_rows.iter().flat_map(|r| &r.cells).collect();
        assert!(cells.iter().all(|c| c.year >= BS_EPOCH_YEAR));
        assert!(cells.iter().all(|c| !(c.adjacent && c.year < BS_EPOCH_YEAR)));

        app.view_year = calendar::BS_MAX_YEAR;
        app.view_month = 12;
        app.build_view();
        let cells: Vec<_> = app.calendar_rows.iter().flat_map(|r| &r.cells).collect();
        assert!(cells.iter().all(|c| c.year <= calendar::BS_MAX_YEAR));
        assert!(cells.iter().all(|c| !(c.adjacent && c.year > calendar::BS_MAX_YEAR)));
    }

    #[test]
    fn test_jump_to_adjacent_day_switches_month() {
        let mut app = test_app();
        let (year, month, day) = app
            .calendar_rows
            .iter()
            .flat_map(|r| &r.cells)
            .find(|c| c.adjacent)
            .map(|c| (c.year, c.month, c.day))
            .expect("an adjacent day");
        app.jump_to_date(year, month, day);
        assert_eq!((app.view_year, app.view_month), (year, month));
        assert_eq!(app.selected_day, Some(day));
    }

    #[test]
    fn test_ad_range_str() {
        let app = test_app();
        assert!(!app.ad_range_str.is_empty());
        assert!(app.ad_range_str.contains('-'));
    }

    #[test]
    fn test_theme_selector_open_close() {
        let mut app = test_app();
        app.open_theme_selector();
        assert_eq!(app.mode, AppMode::ThemeSelector);
        app.close_theme_selector();
        assert_eq!(app.mode, AppMode::Normal);
    }

    #[test]
    fn test_theme_selector_navigation() {
        let mut app = test_app();
        app.theme_selector_selected = 0;
        app.theme_selector_next();
        assert_eq!(app.theme_selector_selected, 1);
        app.theme_selector_prev();
        assert_eq!(app.theme_selector_selected, 0);
    }

    #[test]
    fn test_theme_selector_wrap() {
        let mut app = test_app();
        let len = theme::THEME_NAMES.len();
        app.theme_selector_selected = len - 1;
        app.theme_selector_next();
        assert_eq!(app.theme_selector_selected, 0);
        app.theme_selector_prev();
        assert_eq!(app.theme_selector_selected, len - 1);
    }

    #[test]
    fn test_goto_open_close() {
        let mut app = test_app();
        app.open_goto();
        assert_eq!(app.mode, AppMode::Goto);
        assert!(app.goto_input.is_empty());
        app.close_goto();
        assert_eq!(app.mode, AppMode::Normal);
    }

    #[test]
    fn test_goto_empty_input() {
        let mut app = test_app();
        app.goto_input = "".into();
        app.apply_goto();
        assert!(app.goto_error.is_some());
    }

    #[test]
    fn test_goto_valid_year() {
        let mut app = test_app();
        app.goto_input = "2085".into();
        app.apply_goto();
        assert_eq!(app.view_year, 2085);
        assert_eq!(app.view_month, 1);
        assert_eq!(app.mode, AppMode::Normal);
    }

    #[test]
    fn test_goto_valid_year_month() {
        let mut app = test_app();
        app.goto_input = "2085-08".into();
        app.apply_goto();
        assert_eq!(app.view_year, 2085);
        assert_eq!(app.view_month, 8);
    }

    #[test]
    fn test_goto_out_of_range_year() {
        let mut app = test_app();
        app.goto_input = "3000".into();
        app.apply_goto();
        assert!(app.goto_error.is_some());
    }

    #[test]
    fn test_goto_invalid_month() {
        let mut app = test_app();
        app.goto_input = "2081-13".into();
        app.apply_goto();
        assert!(app.goto_error.is_some());
    }

    #[test]
    fn test_navigate_today() {
        let mut app = test_app();
        app.today_key = Some((2083, 5, 10));
        app.navigate_today();
        assert_eq!(app.view_year, 2083);
        assert_eq!(app.view_month, 5);
    }

    #[test]
    fn test_saturday_detection() {
        let app = test_app();
        let has_saturday = app.calendar_rows.iter().flat_map(|r| &r.cells).any(|c| c.is_saturday);
        assert!(has_saturday);
    }

    #[test]
    fn test_cursor_starts_on_first_day_without_today() {
        let mut app = test_app();
        app.cursor_start();
        assert!(app.cursor);
        assert_eq!(app.selected_day, Some(1));
    }

    #[test]
    fn test_cursor_stop_clears_selection() {
        let mut app = test_app();
        app.cursor_start();
        app.cursor_stop();
        assert!(!app.cursor);
        assert_eq!(app.selected_day, None);
    }

    #[test]
    fn test_cursor_move_within_month() {
        let mut app = test_app();
        app.cursor_start();
        app.cursor_move(1);
        assert_eq!(app.selected_day, Some(2));
        assert_eq!((app.view_year, app.view_month), (2081, 1));
        app.cursor_move(-1);
        assert_eq!(app.selected_day, Some(1));
    }

    #[test]
    fn test_cursor_move_forward_crosses_month() {
        let mut app = test_app();
        let last = get_days_in_month(2081, 1).unwrap();
        app.cursor = true;
        app.selected_day = Some(last);
        app.cursor_move(1);
        assert_eq!((app.view_year, app.view_month), (2081, 2));
        assert_eq!(app.selected_day, Some(1));
    }

    #[test]
    fn test_cursor_move_backward_crosses_month() {
        let mut app = test_app();
        app.cursor = true;
        app.selected_day = Some(1);
        app.cursor_move(-1);
        assert_eq!((app.view_year, app.view_month), (2080, 12));
        let prev_days = get_days_in_month(2080, 12).unwrap();
        assert_eq!(app.selected_day, Some(prev_days));
    }

    #[test]
    fn test_cursor_move_does_nothing_when_off() {
        let mut app = test_app();
        app.selected_day = Some(10);
        app.cursor_move(1);
        assert_eq!(app.selected_day, Some(10));
        assert_eq!((app.view_year, app.view_month), (2081, 1));
    }

    #[test]
    fn test_cursor_today() {
        let mut app = test_app();
        app.today_key = Some((2083, 5, 10));
        app.cursor_today();
        assert!(app.cursor);
        assert_eq!((app.view_year, app.view_month, app.selected_day), (2083, 5, Some(10)));
    }

    #[test]
    fn test_focus_day_prefers_cursor() {
        let mut app = test_app();
        app.hover_bs_day = Some(9);
        assert_eq!(app.focus_day(), Some(9));
        app.selected_day = Some(5);
        assert_eq!(app.focus_day(), Some(5));
    }

    #[test]
    fn test_selected_day_clamped_to_month_length() {
        let mut app = test_app();
        app.cursor = true;
        app.selected_day = Some(32);
        app.build_view();
        let days = get_days_in_month(2081, 1).unwrap();
        assert_eq!(app.selected_day, Some(days));
    }

    #[test]
    fn test_ad_rows_toggle() {
        let mut app = test_app();
        assert!(app.show_ad_rows);
        app.toggle_ad_rows();
        assert!(!app.show_ad_rows);
        app.toggle_ad_rows();
        assert!(app.show_ad_rows);
    }

    #[test]
    fn test_update_flags_fresh_date() {
        let mut app = test_app();
        assert!(app.update());
    }

    #[test]
    fn test_build_view_marks_special_days() {
        let mut app = test_app();
        let new_year = app
            .calendar_rows
            .iter()
            .flat_map(|r| &r.cells)
            .find(|c| !c.adjacent && c.day == 1)
            .and_then(|c| c.special);
        assert_eq!(new_year, Some(crate::calendar::SpecialDay::NepaliNewYear));

        app.view_month = 5;
        app.build_view();
        let birthday = app
            .calendar_rows
            .iter()
            .flat_map(|r| &r.cells)
            .find(|c| !c.adjacent && c.day == 30)
            .and_then(|c| c.special);
        assert_eq!(birthday, Some(crate::calendar::SpecialDay::DeveloperBirthday));
    }

    #[test]
    fn test_special_day_popup_only_opens_on_special_days() {
        let mut app = test_app();
        app.cursor = true;
        app.selected_day = Some(1);
        app.open_special_day();
        assert_eq!(app.mode, AppMode::SpecialDay);
        app.close_special_day();
        assert_eq!(app.mode, AppMode::Normal);

        app.selected_day = Some(2);
        app.open_special_day();
        assert_eq!(app.mode, AppMode::Normal);
    }
}

#[derive(Debug, PartialEq)]
pub enum AppMode {
    Normal,
    ThemeSelector,
    Goto,
    Help,
    YearOverview,
    SpecialDay,
}

pub struct App {
    pub should_quit: bool,
    pub mode:        AppMode,
    pub theme:       Theme,

    pub today:            Option<NepaliDate>,
    pub view_year:        i32,
    pub view_month:       u32,
    pub initial_view_set: bool,

    pub ad_range_str:  String,
    pub calendar_rows: Vec<CalendarRow>,
    pub today_key:     Option<(i32, u32, u32)>,

    pub theme_selector_selected: usize,

    pub goto_input:    String,
    pub goto_error:    Option<String>,
    pub goto_date_key: Option<(i32, u32, u32)>,

    pub help_scroll:     u16,
    pub help_max_scroll: u16,

    pub month_jump_pending: bool,

    pub hover_bs_day:  Option<u32>,
    pub hover_ad_date: Option<String>,

    pub show_ad_rows: bool,
    pub selected_day: Option<u32>,
    pub cursor:       bool,
}

pub struct CalendarCell {
    pub day:            u32,
    pub year:           i32,
    pub month:          u32,
    pub adjacent:       bool,
    pub is_today:       bool,
    pub is_saturday:    bool,
    pub is_sunday:      bool,
    pub is_goto_target: bool,
    pub special:        Option<calendar::SpecialDay>,
    pub ad_day:         u32,
}

pub struct CalendarRow {
    pub cells: Vec<CalendarCell>,
}

pub const BS_MAX: i32 = calendar::BS_MAX_YEAR;

impl App {
    pub fn new(theme_name: &str, no_color: bool) -> Self {
        let mut theme = theme::from_name(theme_name);
        if no_color {
            theme = theme.into_plain();
        }
        let mut app = App {
            should_quit: false,
            mode: AppMode::Normal,
            theme,
            today: None,
            view_year: 2081,
            view_month: 1,
            initial_view_set: false,
            ad_range_str: String::new(),
            calendar_rows: Vec::new(),
            today_key: None,
            theme_selector_selected: 0,
            goto_input: String::new(),
            goto_error: None,
            goto_date_key: None,

            help_scroll: 0,
            help_max_scroll: 0,

            month_jump_pending: false,

            hover_bs_day: None,
            hover_ad_date: None,

            show_ad_rows: true,
            selected_day: None,
            cursor: false,
        };
        app.update();
        app
    }

    #[cfg(test)]
    pub fn new_test(theme_name: &str) -> Self {
        let theme = theme::from_name(theme_name);
        let mut app = App {
            should_quit: false,
            mode: AppMode::Normal,
            theme,
            today: None,
            view_year: 2081,
            view_month: 1,
            initial_view_set: true,
            ad_range_str: String::new(),
            calendar_rows: Vec::new(),
            today_key: None,
            theme_selector_selected: 0,
            goto_input: String::new(),
            goto_error: None,
            goto_date_key: None,

            help_scroll: 0,
            help_max_scroll: 0,

            month_jump_pending: false,

            hover_bs_day: None,
            hover_ad_date: None,

            show_ad_rows: true,
            selected_day: None,
            cursor: false,
        };
        app.build_view();
        app
    }

    /// Returns `true` when the calendar date rolled over (or first run), so the UI redraws.
    pub fn update(&mut self) -> bool {
        let now = Local::now();
        let (y, m, d) = (now.year(), now.month(), now.day());

        let today_changed = match self.today_key {
            Some((ty, tm, td)) => ty != y || tm != m || td != d,
            None => true,
        };

        if today_changed {
            self.today = calendar::ad_to_bs(y, m, d);
            if let Some(ref nd) = self.today {
                self.today_key = Some((nd.year, nd.month, nd.day));
                if !self.initial_view_set {
                    self.view_year = nd.year;
                    self.view_month = nd.month;
                    self.initial_view_set = true;
                    self.build_view();
                }
            }
        }
        today_changed
    }

    pub fn navigate_next(&mut self) {
        if self.view_year >= BS_MAX && self.view_month >= 12 {
            return;
        }
        if self.view_month >= 12 {
            self.view_month = 1;
            self.view_year += 1;
        } else {
            self.view_month += 1;
        }
        self.build_view();
        log::Log::info(&format!("Navigate next: {}/{}", self.view_year, self.view_month));
    }

    pub fn navigate_prev(&mut self) {
        if self.view_year <= BS_EPOCH_YEAR && self.view_month <= 1 {
            return;
        }
        if self.view_month <= 1 {
            self.view_month = 12;
            self.view_year -= 1;
        } else {
            self.view_month -= 1;
        }
        self.build_view();
        log::Log::info(&format!("Navigate prev: {}/{}", self.view_year, self.view_month));
    }

    pub fn navigate_year_next(&mut self) {
        if self.view_year >= BS_MAX {
            return;
        }
        self.view_year += 1;
        self.build_view();
        log::Log::info(&format!("Navigate year next: {}", self.view_year));
    }

    pub fn navigate_year_prev(&mut self) {
        if self.view_year <= BS_EPOCH_YEAR {
            return;
        }
        self.view_year -= 1;
        self.build_view();
        log::Log::info(&format!("Navigate year prev: {}", self.view_year));
    }

    pub fn navigate_today(&mut self) {
        if let Some((y, m, _)) = self.today_key {
            self.view_year = y;
            self.view_month = m;
            self.build_view();
            log::Log::info("Navigate to today");
        }
    }

    pub fn open_theme_selector(&mut self) {
        self.theme_selector_selected = theme::THEME_NAMES
            .iter()
            .position(|t| theme::display_name(t) == self.theme.name)
            .unwrap_or(0);
        self.mode = AppMode::ThemeSelector;
        log::Log::info("Theme selector opened");
    }

    pub fn close_theme_selector(&mut self) {
        self.mode = AppMode::Normal;
        log::Log::info("Theme selector closed");
    }

    pub fn theme_selector_next(&mut self) {
        let len = theme::THEME_NAMES.len();
        self.theme_selector_selected = (self.theme_selector_selected + 1) % len;
    }

    pub fn theme_selector_prev(&mut self) {
        let len = theme::THEME_NAMES.len();
        self.theme_selector_selected = (self.theme_selector_selected + len - 1) % len;
    }

    pub fn theme_selector_first(&mut self) {
        self.theme_selector_selected = 0;
    }

    pub fn theme_selector_last(&mut self) {
        self.theme_selector_selected = theme::THEME_NAMES.len() - 1;
    }

    pub fn apply_selected_theme(&mut self) {
        let name = theme::THEME_NAMES[self.theme_selector_selected];
        self.theme = theme::from_name(name);
        self.mode = AppMode::Normal;

        let mut config = Config::load();
        config.theme = Some(name.to_string());
        if let Err(e) = config.save() {
            log::Log::error(&format!("Failed to save theme config: {e}"));
        }
        log::Log::info(&format!("Theme changed to {}", name));
    }

    pub fn open_goto(&mut self) {
        self.goto_input.clear();
        self.goto_error = None;
        self.mode = AppMode::Goto;
        log::Log::info("Goto opened");
    }

    pub fn close_goto(&mut self) {
        self.mode = AppMode::Normal;
        self.goto_error = None;
        log::Log::info("Goto closed");
    }

    pub fn open_help(&mut self) {
        self.help_scroll = 0;
        self.mode = AppMode::Help;
        log::Log::info("Help opened");
    }

    pub fn close_help(&mut self) {
        self.help_scroll = 0;
        self.mode = AppMode::Normal;
        log::Log::info("Help closed");
    }

    pub fn open_year_overview(&mut self) {
        self.mode = AppMode::YearOverview;
        log::Log::info(&format!("Year overview opened ({})", self.view_year));
    }

    pub fn close_year_overview(&mut self) {
        self.mode = AppMode::Normal;
        log::Log::info("Year overview closed");
    }

    pub fn year_prev(&mut self) {
        if self.view_year > BS_EPOCH_YEAR {
            self.view_year -= 1;
            log::Log::info(&format!("Year overview prev: {}", self.view_year));
        }
    }

    pub fn year_next(&mut self) {
        if self.view_year < BS_MAX {
            self.view_year += 1;
            log::Log::info(&format!("Year overview next: {}", self.view_year));
        }
    }

    pub fn year_today(&mut self) {
        if let Some(ref nd) = self.today {
            self.view_year = nd.year;
            self.view_month = nd.month;
        }
    }

    pub fn apply_goto(&mut self) {
        let input = self.goto_input.trim().to_string();
        if input.is_empty() {
            self.goto_error = Some("Enter a date (e.g. 2081, 2081-03, or 2081-03-15)".into());
            return;
        }

        let parts: Vec<&str> = input.splitn(3, '-').collect();
        let year: i32 = match parts.first().and_then(|p| p.parse().ok()) {
            Some(y) if (calendar::BS_EPOCH_YEAR..=BS_MAX).contains(&y) => y,
            _ => {
                self.goto_error = Some(format!(
                    "Year must be {}-{} (AD ~1918-2044)",
                    calendar::BS_EPOCH_YEAR,
                    BS_MAX
                ));
                return;
            }
        };

        let month: u32 = match parts.get(1) {
            Some(&m) => match m.parse::<u32>() {
                Ok(m) if (1..=12).contains(&m) => m,
                _ => {
                    self.goto_error = Some("Month must be 1-12".into());
                    return;
                }
            },
            None => 1,
        };

        let day: Option<u32> = if let Some(&d) = parts.get(2) {
            let day: u32 = match d.parse() {
                Ok(d) if (1..=32).contains(&d) => d,
                _ => {
                    self.goto_error = Some("Invalid day".into());
                    return;
                }
            };
            let Some(days_in_m) = get_days_in_month(year, month) else {
                self.goto_error = Some("Date out of range".into());
                return;
            };
            if day > days_in_m {
                self.goto_error = Some(format!("{}/{} has only {} days", year, month, days_in_m));
                return;
            }
            Some(day)
        } else {
            None
        };

        self.view_year = year;
        self.view_month = month;
        self.goto_date_key = day.map(|d| (year, month, d));
        self.build_view();
        self.mode = AppMode::Normal;
        self.goto_error = None;
        log::Log::info(&format!("Goto: {}/{}", year, month));
    }

    pub fn jump_to_month(&mut self, month: u32) {
        if (1..=12).contains(&month) {
            self.view_month = month;
            self.build_view();
            log::Log::info(&format!("Jump to month {}", month));
        }
    }

    pub fn jump_to_date(&mut self, year: i32, month: u32, day: u32) {
        if !(BS_EPOCH_YEAR..=calendar::BS_MAX_YEAR).contains(&year) || !(1..=12).contains(&month) {
            return;
        }
        if get_days_in_month(year, month).is_none_or(|days| day == 0 || day > days) {
            return;
        }
        self.view_year = year;
        self.view_month = month;
        self.selected_day = Some(day);
        self.cursor = true;
        self.build_view();
        log::Log::info(&format!("Jump to {year}/{month}/{day}"));
    }

    pub fn update_hover(&mut self, row_idx: usize, col_idx: usize) {
        if let Some(row) = self.calendar_rows.get(row_idx)
            && let Some(cell) = row.cells.get(col_idx)
        {
            if cell.day == 0 || cell.adjacent {
                self.hover_bs_day = None;
                self.hover_ad_date = None;
                return;
            }
            let day = cell.day;
            self.hover_bs_day = Some(day);
            if let Some(ad) = calendar::bs_to_ad(cell.year, cell.month, day) {
                self.hover_ad_date = Some(ad.format("%A, %B %d, %Y").to_string());
            } else {
                self.hover_ad_date = None;
            }
            return;
        }
        self.hover_bs_day = None;
        self.hover_ad_date = None;
    }

    pub fn clear_hover(&mut self) {
        self.hover_bs_day = None;
        self.hover_ad_date = None;
    }

    pub fn cursor_start(&mut self) {
        let day = match self.today_key {
            Some((y, m, d)) if y == self.view_year && m == self.view_month => d,
            _ => 1,
        };
        self.selected_day = Some(day);
        self.cursor = true;
        log::Log::info(&format!("Day cursor on: {}/{}/{}", self.view_year, self.view_month, day));
    }

    pub fn cursor_stop(&mut self) {
        self.cursor = false;
        self.selected_day = None;
        log::Log::info("Day cursor off");
    }

    /// Steps into the neighbouring month when it walks off either edge.
    pub fn cursor_move(&mut self, delta: i32) {
        if !self.cursor {
            return;
        }
        let cur = self.selected_day.unwrap_or(1) as i64 + i64::from(delta);
        let days = get_days_in_month(self.view_year, self.view_month).unwrap_or(30) as i64;

        if (1..=days).contains(&cur) {
            self.selected_day = Some(cur as u32);
        } else if cur < 1 {
            self.navigate_prev();
            let prev_days = get_days_in_month(self.view_year, self.view_month).unwrap_or(30) as i64;
            self.selected_day = Some((prev_days + cur) as u32);
        } else {
            self.navigate_next();
            self.selected_day = Some((cur - days) as u32);
        }
        log::Log::info(&format!(
            "Day cursor: {}/{}/{}",
            self.view_year,
            self.view_month,
            self.selected_day.unwrap_or(0)
        ));
    }

    pub fn cursor_today(&mut self) {
        self.navigate_today();
        if let Some((y, m, d)) = self.today_key
            && y == self.view_year
            && m == self.view_month
        {
            self.selected_day = Some(d);
            self.cursor = true;
        }
    }

    pub fn toggle_ad_rows(&mut self) {
        self.show_ad_rows = !self.show_ad_rows;
        log::Log::info(&format!("AD rows: {}", if self.show_ad_rows { "on" } else { "off" }));
    }

    pub fn focus_day(&self) -> Option<u32> {
        self.selected_day.or(self.hover_bs_day)
    }

    pub fn special_day_for(&self, day: u32) -> Option<calendar::SpecialDay> {
        calendar::special_day(self.view_year, self.view_month, day)
    }

    pub fn selected_special_day(&self) -> Option<calendar::SpecialDay> {
        self.selected_day.and_then(|day| self.special_day_for(day))
    }

    pub fn open_special_day(&mut self) {
        let Some(special) = self.selected_special_day() else {
            return;
        };
        self.mode = AppMode::SpecialDay;
        log::Log::info(&format!("Special day opened: {}", special.label()));
    }

    pub fn close_special_day(&mut self) {
        self.mode = AppMode::Normal;
        log::Log::info("Special day closed");
    }

    pub fn prev_month_info(&self) -> (u32, i32) {
        if self.view_month <= 1 {
            (12, self.view_year - 1)
        } else {
            (self.view_month - 1, self.view_year)
        }
    }

    pub fn next_month_info(&self) -> (u32, i32) {
        if self.view_month >= 12 {
            (1, self.view_year + 1)
        } else {
            (self.view_month + 1, self.view_year)
        }
    }

    pub fn build_view(&mut self) {
        let Some(days) = get_days_in_month(self.view_year, self.view_month) else {
            return;
        };
        let Some(start_wd) = month_start_weekday(self.view_year, self.view_month) else {
            return;
        };
        let Some((ad_start, ad_end)) = month_ad_range(self.view_year, self.view_month) else {
            return;
        };

        self.ad_range_str =
            format!("{} - {}", ad_start.format("%b %d"), ad_end.format("%b %d, %Y"),);

        let (prev_year, prev_month) = if self.view_month == 1 {
            (self.view_year - 1, 12)
        } else {
            (self.view_year, self.view_month - 1)
        };
        let prev_days = if prev_year >= BS_EPOCH_YEAR {
            get_days_in_month(prev_year, prev_month).unwrap_or(0)
        } else {
            0
        };
        let (next_year, next_month) = if self.view_month == 12 {
            (self.view_year + 1, 1)
        } else {
            (self.view_year, self.view_month + 1)
        };
        let next_days = if next_year <= calendar::BS_MAX_YEAR {
            get_days_in_month(next_year, next_month).unwrap_or(0)
        } else {
            0
        };

        let weeks = (start_wd + days as usize).div_ceil(7).clamp(5, 6);
        let mut rows: Vec<CalendarRow> = Vec::with_capacity(weeks);

        for week in 0..weeks {
            let mut cells: Vec<CalendarCell> = Vec::with_capacity(7);
            for col in 0..7 {
                let offset = (week * 7 + col) as i64 - start_wd as i64 + 1;

                let (year, month, day, adjacent) = if offset < 1 {
                    if prev_days == 0 {
                        (self.view_year, self.view_month, 0, false)
                    } else {
                        (prev_year, prev_month, (prev_days as i64 + offset) as u32, true)
                    }
                } else if offset > days as i64 {
                    if next_days == 0 {
                        (self.view_year, self.view_month, 0, false)
                    } else {
                        (next_year, next_month, (offset - days as i64) as u32, true)
                    }
                } else {
                    (self.view_year, self.view_month, offset as u32, false)
                };

                let in_view = !adjacent && day > 0;
                let is_today = in_view
                    && self.today_key.is_some_and(|(ty, tm, td)| {
                        ty == self.view_year && tm == self.view_month && td == day
                    });
                let is_goto_target = in_view
                    && self.goto_date_key.is_some_and(|(gy, gm, gd)| {
                        gy == self.view_year && gm == self.view_month && gd == day
                    });
                let special = if in_view {
                    calendar::special_day(self.view_year, self.view_month, day)
                } else {
                    None
                };
                let ad_day = if day > 0 {
                    calendar::bs_to_ad(year, month, day).map_or(0, |d| d.day())
                } else {
                    0
                };

                cells.push(CalendarCell {
                    day,
                    year,
                    month,
                    adjacent,
                    is_today,
                    is_saturday: col == 6,
                    is_sunday: col == 0,
                    is_goto_target,
                    special,
                    ad_day,
                });
            }
            rows.push(CalendarRow { cells });
        }

        self.calendar_rows = rows;

        // The cursor may have been left pointing at a day this month lacks.
        if let Some(sd) = self.selected_day
            && sd > days
        {
            self.selected_day = Some(days);
        }
        self.hover_bs_day = None;
        self.hover_ad_date = None;
    }
}
