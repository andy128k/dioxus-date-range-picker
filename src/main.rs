mod components;
mod date_range_picker;

use crate::date_range_picker::DateRangePicker;
use dioxus::prelude::*;
use time::{Date, Month};

// const FAVICON: Asset = asset!("/assets/favicon.ico");
// const MAIN_CSS: Asset = asset!("/assets/main.css");
// const HEADER_SVG: Asset = asset!("/assets/header.svg");
const DX_COMPONENTS_THEME: Asset = asset!("/assets/dx-components-theme.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        // document::Link { rel: "icon", href: FAVICON }
        // document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: DX_COMPONENTS_THEME }
        Hero {}
    }
}

#[component]
pub fn Hero() -> Element {
    let mut range = use_signal(|| {
        (
            Date::from_calendar_date(2025, Month::October, 22).unwrap(),
            Date::from_calendar_date(2025, Month::November, 22).unwrap(),
        )
    });

    rsx! {
        div {
            // id: "hero",
            // img { src: HEADER_SVG, id: "header" }
            // div { id: "links",
            //     a { href: "https://dioxuslabs.com/learn/0.7/", "📚 Learn Dioxus" }
            //     a { href: "https://dioxuslabs.com/awesome", "🚀 Awesome Dioxus" }
            //     a { href: "https://github.com/dioxus-community/", "📡 Community Libraries" }
            //     a { href: "https://github.com/DioxusLabs/sdk", "⚙️ Dioxus Development Kit" }
            //     a { href: "https://marketplace.visualstudio.com/items?itemName=DioxusLabs.dioxus", "💫 VSCode Extension" }
            //     a { href: "https://discord.gg/XgGxMSkvUM", "👋 Community Discord" }
            // }

            DateRangePicker { value: range.read().clone(), on_change: move |v| range.set(v) }
        }
    }
}
