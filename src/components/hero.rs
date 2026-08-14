// src/components/hero.rs — Liam Abourousse Portfolio × Leptos 0.7

use crate::content;
use leptos::prelude::*;

#[component]
pub fn Hero() -> impl IntoView {
    let c = content::load();
    let h = c.hero;
    let stats = h.stats.clone();
    view! {
        <section class="hero-section grid grid-cols-1 lg:grid-cols-12 border-b">
            <div class="hidden lg:flex lg:col-span-2 p-[clamp(16px,2.5vw,32px)] flex-col justify-center border-r">
                <p class="font-sans text-[0.6rem] font-medium tracking-normal uppercase text-muted [writing-mode:vertical-rl] [text-orientation:mixed]">{c.meta.edition}</p>
            </div>
            <div class="hero-copy col-span-full lg:col-span-6 min-w-0 p-[clamp(32px,5vw,80px)] flex flex-col justify-center border-r">
                <h1 class="hero-title font-serif font-black leading-[0.95] tracking-normal">
                    <span class="line">{h.headline_1}</span>
                    <span class="line italic">{h.headline_2}</span>
                </h1>
                <p class="hero-body text-[clamp(0.85rem,1.1vw,1rem)] leading-[1.7] text-muted max-w-[560px] mt-7">{h.body}</p>
            </div>
            <div class="col-span-full lg:col-span-4 flex flex-col min-h-0">
                <figure class="portrait-panel relative flex-1 min-h-[360px] lg:min-h-[420px] border-b overflow-hidden bg-bg-dark">
                    <img
                        src=h.portrait
                        alt=h.portrait_alt
                        loading="eager"
                        decoding="async"
                        class="absolute inset-0 h-full w-full object-cover object-[50%_38%]"
                    />
                    <figcaption class="absolute left-0 bottom-0 right-0 border-t bg-bg/90 px-[clamp(16px,2.5vw,32px)] py-3 text-[0.58rem] font-semibold tracking-normal text-text uppercase">
                        "Paris // Software Engineer // Maritime data"
                    </figcaption>
                </figure>
                <div class="hero-stats shrink-0">
                    {stats.into_iter().map(|s| {
                        let has_sub = !s.sublabel.is_empty();
                        view! {
                            <div class="stat-block flex flex-col justify-center gap-2 p-[clamp(16px,2.5vw,32px)]">
                                <p class="stat-headline font-serif font-black text-red tracking-normal">
                                    <span class="stat-line">{s.num}</span>
                                    <span class="stat-line">{s.label}</span>
                                </p>
                                {has_sub.then(|| view! {
                                    <span class="text-[0.55rem] tracking-normal text-muted/80 normal-case leading-snug">{s.sublabel}</span>
                                })}
                            </div>
                        }
                    }).collect_view()}
                </div>
            </div>
        </section>
    }
}
