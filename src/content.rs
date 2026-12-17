// src/content.rs
//
// All portfolio data lives in /content.json — edit that file to update
// every section of the site. This module parses it once at startup using
// include_str! (embedded at compile time, zero HTTP request needed).

use serde::Deserialize;

// ── JSON shapes ───────────────────────────────────────────────────────────────

#[derive(Deserialize, Clone)]
pub struct Meta {
    pub issue: String,
    pub edition: String,
    pub ticker_top: String,
    pub ticker_bottom: String,
}

#[derive(Deserialize, Clone)]
pub struct Stat {
    pub num: String,
    pub label: String,
    #[serde(default)]
    pub sublabel: String,
}

#[derive(Deserialize, Clone)]
pub struct Hero {
    pub headline_1: String,
    pub headline_2: String,
    pub body: String,
    pub portrait: String,
    pub portrait_alt: String,
    pub caption: String,
    pub stats: Vec<Stat>,
}

#[derive(Deserialize, Clone)]
pub struct Philosophy {
    pub eyebrow: String,
    pub headline_1: String,
    pub headline_2: String,
    pub body: String,
    pub steps: Vec<String>,
}

#[derive(Deserialize, Clone)]
pub struct Project {
    pub num: String,
    pub title: String,
    pub subtitle: String,
    pub tags: Vec<String>,
    pub desc: String,
    pub accent: String,
    pub href: String,
    /// Visible link label, so the row reads as a link without hover (touch screens).
    #[serde(default)]
    pub cta: String,
}

#[derive(Deserialize, Clone)]
pub struct CvEntry {
    pub years: String,
    pub role: String,
    pub org: String,
    #[serde(default)]
    pub subtitle: String,
    pub desc: String,
}

#[derive(Deserialize, Clone)]
pub struct SkillBucket {
    pub title: String,
    pub color: String,
    pub list: String,
}

#[derive(Deserialize, Clone)]
pub struct Skills {
    pub buckets: Vec<SkillBucket>,
}

#[derive(Deserialize, Clone)]
pub struct RecItem {
    pub org: String,
    pub award: String,
}

#[derive(Deserialize, Clone)]
pub struct Article {
    pub kind: String,
    pub title: String,
    pub href: String,
}

#[derive(Deserialize, Clone)]
pub struct Contact {
    pub email: String,
    pub phone: String,
    pub github: String,
    pub linkedin: String,
    pub cv_en: String,
}

#[derive(Deserialize, Clone)]
pub struct Footer {
    pub left: String,
    pub right: String,
}

#[derive(Deserialize, Clone)]
pub struct Content {
    pub meta: Meta,
    pub hero: Hero,
    pub philosophy: Philosophy,
    pub projects: Vec<Project>,
    pub experience: Vec<CvEntry>,
    pub skills: Skills,
    pub recognition: Vec<RecItem>,
    pub articles: Vec<Article>,
    pub contact: Contact,
    pub footer: Footer,
}

// ── Compile-time embed ────────────────────────────────────────────────────────

/// Returns the parsed content.json, embedded at compile time.
/// If the JSON is malformed the build will panic with a clear error.
pub fn load() -> Content {
    const RAW: &str = include_str!("../content.json");
    serde_json::from_str(RAW).expect("content.json is invalid JSON — check syntax and re-build")
}
