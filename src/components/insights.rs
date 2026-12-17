// src/components/insights.rs — Liam Abourousse Portfolio × Leptos 0.7

use crate::components::pdf_modal::{is_pdf_href, preview_on_click, PdfPreviewHandle};
use crate::content;
use leptos::prelude::*;

#[component]
pub fn Insights() -> impl IntoView {
    let articles = content::load().articles;
    let preview = use_context::<PdfPreviewHandle>().expect("PdfPreviewHandle");

    view! {
        <section class="insights-section">
            <div class="grid grid-cols-12 border-b">
                <div class="col-span-12 p-[clamp(16px,2.5vw,32px)] flex flex-col justify-center border-b">
                    <h2 class="section-heading font-sans text-[0.7rem] font-semibold tracking-normal uppercase text-muted">"DOCUMENTS & WRITING"</h2>
                </div>
            </div>
            {articles.into_iter().map(|a| {
                let is_pdf = is_pdf_href(&a.href);
                let mut on_click = preview_on_click(preview, a.href.clone(), a.title.clone());
                view! {
                    <a href=a.href target="_blank" rel="noreferrer"
                       class="article-row grid grid-cols-[6.75rem_minmax(0,1fr)_auto] md:grid-cols-12 border-b hover-target"
                       on:click=move |ev| if is_pdf { on_click(ev) }>
                        <div class="col-span-1 md:col-span-2 p-[clamp(16px,2.5vw,32px)] border-r text-[0.6rem] font-semibold tracking-normal text-red flex items-center whitespace-nowrap">{a.kind}</div>
                        <div class="min-w-0 col-span-1 md:col-span-9 p-[clamp(16px,2.5vw,32px)] border-r font-serif text-[clamp(0.9rem,1.5vw,1.3rem)] font-bold flex items-center">{a.title}</div>
                        <div class="col-span-1 md:col-span-1 p-[clamp(16px,2.5vw,32px)] text-[1.2rem] flex items-center justify-center art-arrow">"↗"</div>
                    </a>
                }
            }).collect_view()}
        </section>
    }
}
