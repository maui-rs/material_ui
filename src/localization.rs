use super::*;
use std::collections::HashMap;

/// Static UI strings. Month headings are formatted by the locale, independently
/// of the text direction. Weekdays are listed starting with Sunday.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaterialStrings {
    pub rows_per_page: &'static str,
    pub select_all: &'static str,
    pub no_results: &'static str,
    pub back: &'static str,
    pub open_drawer: &'static str,
    pub clear: &'static str,
    pub remove: &'static str,
    pub close: &'static str,
    pub confirm: &'static str,
    pub cancel: &'static str,
    pub previous_year: &'static str,
    pub next_year: &'static str,
    pub previous_month: &'static str,
    pub next_month: &'static str,
    pub weekdays: [&'static str; 7],
    pub month_heading: &'static str,
    pub months: [&'static str; 12],
    pub year: &'static str,
    pub start_date: &'static str,
    pub end_date: &'static str,
    pub time_modes: [&'static str; 3],
    pub enter_date: &'static str,
    pub invalid_date: &'static str,
    pub date_pattern: &'static str,
    pub monday_first: bool,
    pub twelve_hour: bool,
    pub hour: &'static str,
    pub minute: &'static str,
    pub period: [&'static str; 2],
    pub edit_menu: ui::EditMenuLabels,
    pub previous_item: &'static str,
    pub next_item: &'static str,
    pub refresh: &'static str,
    pub refreshing: &'static str,
    pub licenses: &'static str,
    pub reorder: &'static str,
    pub release_to_refresh: &'static str,
}
impl MaterialStrings {
    pub const ENGLISH: Self = Self {
        licenses: "Licenses",
        reorder: "Reorder",
        rows_per_page: "Rows per page",
        select_all: "Select all",
        no_results: "No results",
        back: "Back",
        open_drawer: "Open navigation drawer",
        clear: "Clear",
        remove: "Remove",
        close: "Close",
        confirm: "OK",
        cancel: "Cancel",
        previous_year: "Previous year",
        next_year: "Next year",
        previous_month: "Previous month",
        next_month: "Next month",
        weekdays: ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"],
        month_heading: "{month} {year}",
        months: [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ],
        year: "Year",
        start_date: "Start date",
        end_date: "End date",
        time_modes: ["Scroll", "Input", "Dial"],
        enter_date: "Enter date",
        invalid_date: "Invalid date",
        date_pattern: "%Y-%m-%d",
        monday_first: true,
        twelve_hour: false,
        hour: "Hour",
        minute: "Minute",
        period: ["AM", "PM"],
        edit_menu: ui::EditMenuLabels::ENGLISH,
        previous_item: "Previous item",
        next_item: "Next item",
        refresh: "Refresh",
        refreshing: "Refreshing",
        release_to_refresh: "Release to refresh",
    };
    pub const CHINESE: Self = Self {
        licenses: "许可协议",
        reorder: "调整顺序",
        rows_per_page: "每页行数",
        select_all: "全选",
        no_results: "无结果",
        back: "返回",
        open_drawer: "打开导航抽屉",
        clear: "清空",
        remove: "移除",
        close: "关闭",
        confirm: "确定",
        cancel: "取消",
        previous_year: "上一年",
        next_year: "下一年",
        previous_month: "上个月",
        next_month: "下个月",
        weekdays: ["日", "一", "二", "三", "四", "五", "六"],
        month_heading: "{year} 年 {month} 月",
        months: [
            "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12",
        ],
        year: "年份",
        start_date: "开始日期",
        end_date: "结束日期",
        time_modes: ["滚动", "输入", "表盘"],
        enter_date: "输入日期",
        invalid_date: "日期无效",
        date_pattern: "%Y/%m/%d",
        monday_first: true,
        twelve_hour: false,
        hour: "小时",
        minute: "分钟",
        period: ["上午", "下午"],
        edit_menu: ui::EditMenuLabels::CHINESE,
        previous_item: "上一项",
        next_item: "下一项",
        refresh: "刷新",
        refreshing: "正在刷新",
        release_to_refresh: "松开刷新",
    };
    pub const EN_US: Self = Self {
        date_pattern: "%m/%d/%Y",
        monday_first: false,
        twelve_hour: true,
        ..Self::ENGLISH
    };
    pub const EN_GB: Self = Self {
        date_pattern: "%d/%m/%Y",
        ..Self::ENGLISH
    };
    pub fn format_date(&self, date: Date) -> String {
        date.strftime(self.date_pattern).to_string()
    }
    pub fn parse_date(&self, text: &str) -> Option<Date> {
        Date::strptime(self.date_pattern, text.trim()).ok()
    }
    pub fn format_time(&self, time: Time) -> String {
        if self.twelve_hour {
            format!(
                "{} {}",
                time.strftime("%I:%M"),
                self.period[usize::from(time.hour() >= 12)]
            )
        } else {
            time.strftime("%H:%M").to_string()
        }
    }
    pub fn month_title(&self, date: Date) -> String {
        self.month_heading
            .replace("{year}", &date.year().to_string())
            .replace("{month}", self.months[(date.month() - 1) as usize])
    }
    pub fn current<'a>(w: &'a Window, cx: &'a App) -> &'a Self {
        if let Some(strings) = w.inherited::<Self>() {
            return strings;
        }
        let Some(locales) = cx.try_global::<Localizations>() else {
            return &Self::ENGLISH;
        };
        locales.resolve(w.system_preferences().locale.as_deref().unwrap_or("en"))
    }
    /// Apply to a subtree, including field actions and popup content.
    pub fn scope(self, child: impl IntoElement) -> ui::Scope {
        ui::scope(self, child)
    }
}
fn builtin(locale: &str) -> &'static MaterialStrings {
    let mut parts = locale.split(['-', '_']);
    let language = parts.next().unwrap_or_default();
    if language.eq_ignore_ascii_case("zh") {
        return &MaterialStrings::CHINESE;
    }
    if language.eq_ignore_ascii_case("en")
        && let Some(region) = parts.find(|s| s.len() == 2)
    {
        if region.eq_ignore_ascii_case("us") {
            return &MaterialStrings::EN_US;
        }
        if region.eq_ignore_ascii_case("gb") {
            return &MaterialStrings::EN_GB;
        }
    }
    &MaterialStrings::ENGLISH
}

/// Exact locale, then progressively shorter subtags, then the built-in locale.
#[derive(Default)]
pub struct Localizations(HashMap<String, MaterialStrings>);
impl maui::Global for Localizations {}
impl Localizations {
    pub fn with(mut self, locale: &str, strings: MaterialStrings) -> Self {
        self.0
            .insert(locale.replace('_', "-").to_ascii_lowercase(), strings);
        self
    }
    pub fn resolve(&self, locale: &str) -> &MaterialStrings {
        let normalized = locale.replace('_', "-").to_ascii_lowercase();
        let mut tag = normalized.as_str();
        loop {
            if let Some(strings) = self.0.get(tag) {
                return strings;
            }
            let Some((prefix, _)) = tag.rsplit_once('-') else {
                return builtin(locale);
            };
            tag = prefix;
        }
    }
    /// Opt into system locale resolution for the entire application.
    /// Without a registry, components use English or the nearest explicit scope.
    pub fn install(self, cx: &mut App) {
        cx.set_global(self);
        cx.refresh_windows()
    }
}
