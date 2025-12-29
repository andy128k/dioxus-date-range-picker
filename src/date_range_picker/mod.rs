use crate::components::{calendar::*, popover::*};
use dioxus::{logger::tracing, prelude::*};
use dioxus_primitives::ContentAlign;
use time::{Date, Duration, Month, Weekday};

pub type DateRange = (Date, Date);

pub trait DateExt {
    fn today() -> Self;
    fn add_days(&self, days: i32) -> Self;
    fn start_of_week(&self) -> Self;
    fn first_day_of_month(&self) -> Self;
    fn last_day_of_month(&self) -> Self;
    fn next_month(&self) -> Self;
}

impl DateExt for Date {
    fn today() -> Self {
        let js_now = web_sys::js_sys::Date::new_0();
        Self::from_calendar_date(
            js_now.get_full_year() as i32,
            Month::try_from(js_now.get_month() as u8 + 1).unwrap(),
            js_now.get_date() as u8,
        )
        .unwrap()
    }

    fn add_days(&self, days: i32) -> Self {
        self.saturating_add(Duration::days(days as i64))
    }

    fn start_of_week(&self) -> Self {
        let weekday = self.weekday().number_days_from_monday();
        self.add_days(-(weekday as i32))
    }

    fn first_day_of_month(&self) -> Self {
        self.replace_day(1).unwrap()
    }

    fn last_day_of_month(&self) -> Self {
        self.replace_day(self.month().length(self.year())).unwrap()
    }

    fn next_month(&self) -> Self {
        self.last_day_of_month().add_days(1)
    }
}

#[component]
pub fn DateRangePicker(value: DateRange, on_change: Callback<DateRange>) -> Element {
    let mut open = use_signal(|| false);
    let mut view_dates =
        use_signal(|| (value.0.first_day_of_month(), value.1.first_day_of_month()));

    let mut set_view_dates = move |range: DateRange| {
        tracing::error!("set_view_dates");

        let new_view_dates = (range.0.first_day_of_month(), range.1.first_day_of_month());
        if view_dates() != new_view_dates {
            view_dates.set(new_view_dates);
        }
    };
    let mut change_dates = move |range: DateRange| {
        tracing::error!("change_dates");

        set_view_dates(range);
        on_change.call(range);
    };
    let handle_open_change = move |v| {
        if v {
            set_view_dates(value);
        }
        open.set(v);
    };

    rsx! {
        document::Link { rel: "stylesheet", href: asset!("./style.css") }
        PopoverRoot { open: open(), on_open_change: handle_open_change,
            PopoverTrigger { {format!("{} - {}", value.0, value.1)} }
            PopoverContent { align: ContentAlign::Start,
                div { class: "date-range-picker__popup",
                    div { class: "date-range-picker__choices",
                        div { class: "date-range-picker__presets",
                            button {
                                onclick: move |event| {
                                    event.prevent_default();
                                    event.stop_propagation();
                                    let start = Date::today().start_of_week();
                                    let end = start.add_days(6);
                                    change_dates((start, end));
                                },
                                "Current Week"
                            }
                            button {
                                onclick: move |event| {
                                    event.prevent_default();
                                    event.stop_propagation();
                                    let start_current_week = Date::today().start_of_week();
                                    let start = start_current_week.add_days(-7);
                                    let end = start_current_week.add_days(-1);
                                    change_dates((start, end));
                                },
                                "Previous Week"
                            }
                            button {
                                onclick: move |event| {
                                    event.prevent_default();
                                    event.stop_propagation();
                                    let today = Date::today();
                                    change_dates((today.add_days(-6), today));
                                },
                                "Last 7 Days"
                            }
                            button {
                                onclick: move |event| {
                                    event.prevent_default();
                                    event.stop_propagation();
                                    let today = Date::today();
                                    change_dates((today.first_day_of_month(), today.last_day_of_month()));
                                },
                                "Current Month"
                            }
                            button {
                                onclick: move |event| {
                                    event.prevent_default();
                                    event.stop_propagation();
                                    let start = Date::today().first_day_of_month().next_month();
                                    let end = start.last_day_of_month();
                                    change_dates((start, end));
                                },
                                "Next Month"
                            }
                            button {
                                onclick: move |event| {
                                    event.prevent_default();
                                    event.stop_propagation();
                                    let today = Date::today();
                                    change_dates((today, today));
                                },
                                "Today"
                            }
                        }
                        Calendar {
                            first_day_of_week: Weekday::Monday,
                            selected_date: value.0,
                            on_date_change: move |new_date| {
                                if let Some(new_date) = new_date && new_date != value.0 {
                                    on_change.call((new_date, value.1));
                                }
                            },
                            view_date: view_dates().0,
                            on_view_change: move |v| {
                                let mut w = view_dates.write();
                                *w = (v, w.1);
                            },
                            CalendarView {
                                CalendarHeader {
                                    CalendarNavigation {
                                        CalendarPreviousMonthButton {}
                                        CalendarSelectMonth {}
                                        CalendarSelectYear {}
                                        CalendarNextMonthButton {}
                                    }
                                }
                                CalendarGrid {}
                            }
                        }
                        Calendar {
                            first_day_of_week: Weekday::Monday,
                            selected_date: value.1,
                            on_date_change: move |new_date| {
                                if let Some(new_date) = new_date && new_date != value.1 {
                                    on_change.call((value.0, new_date));
                                }
                            },
                            view_date: view_dates().1,
                            on_view_change: move |v| {
                                let mut w = view_dates.write();
                                *w = (w.0, v);
                            },
                            CalendarView {
                                CalendarHeader {
                                    CalendarNavigation {
                                        CalendarPreviousMonthButton {}
                                        CalendarSelectMonth {}
                                        CalendarSelectYear {}
                                        CalendarNextMonthButton {}
                                    }
                                }
                                CalendarGrid {}
                            }
                        }
                    }
                    div { class: "date-range-picker__buttons",
                        button {
                            onclick: move |event| {
                                event.prevent_default();
                                event.stop_propagation();
                                open.set(false);
                            },
                            "Close"
                        }
                    }
                }
            }
        }
    }
}
