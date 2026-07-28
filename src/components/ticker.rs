// src/components/ticker.rs — Liam Abourousse Portfolio × Leptos 0.7
//
// ── UI COMPONENT ─────────────────────────────────────────────────────────────
// Fully encapsulated component. Data is injected statically at compile time.
// ─────────────────────────────────────────────────────────────────────────────

use crate::content;
use leptos::prelude::*;

#[component]
pub fn Ticker(#[prop(default = false)] reverse: bool) -> impl IntoView {
    let track_class = if reverse {
        "ticker-track reverse"
    } else {
        "ticker-track"
    };

    let meta = content::load().meta;
    let text = if reverse {
        meta.ticker_bottom
    } else {
        meta.ticker_top
    };
    let wrap_class = if text.trim().is_empty() {
        "ticker-wrap ticker-wrap-empty overflow-hidden flex"
    } else {
        "ticker-wrap overflow-hidden py-3 border-b flex"
    };

    let t1 = text.clone();
    let t2 = text.clone();

    view! {
        <div class=wrap_class>
            <div class={format!("{} flex w-max items-center pr-4", track_class)}>
                <span class="font-sans text-[0.65rem] font-medium tracking-normal uppercase text-muted whitespace-nowrap pr-4">{t1.clone()}</span>
                <span class="font-sans text-[0.65rem] font-medium tracking-normal uppercase text-muted whitespace-nowrap pr-4">{t2.clone()}</span>
            </div>
            <div class={format!("{} flex w-max items-center pr-4", track_class)} aria-hidden="true">
                <span class="font-sans text-[0.65rem] font-medium tracking-normal uppercase text-muted whitespace-nowrap pr-4">{t1}</span>
                <span class="font-sans text-[0.65rem] font-medium tracking-normal uppercase text-muted whitespace-nowrap pr-4">{t2}</span>
            </div>
        </div>
    }
}
