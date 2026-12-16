//! Offset pagination shaped like the [pagy](https://github.com/ddnexus/pagy) gem.
//!
//! `Pagy` is a small, pure value type: give it a record count, a page number and
//! a page size, then use it to slice a collection and render navigation. The
//! optional `axum` feature adds a [`PageQuery`] extractor that reads `page` and
//! `per` from the query string and never rejects a request.
//!
//! ```
//! use pagy::{Pagy, SeriesItem};
//!
//! let pagy = Pagy::new(95, 3, 10).unwrap();
//! assert_eq!(pagy.last(), 10);
//! assert_eq!((pagy.from(), pagy.to()), (21, 30));
//! assert_eq!(
//!     pagy.series(),
//!     vec![
//!         SeriesItem::Page(1),
//!         SeriesItem::Page(2),
//!         SeriesItem::Page(3),
//!         SeriesItem::Page(4),
//!         SeriesItem::Page(5),
//!         SeriesItem::Gap,
//!         SeriesItem::Page(10),
//!     ]
//! );
//! assert_eq!(pagy.next_page(), Some(4));
//! ```
//!
//! # Behaviour notes
//!
//! - `page == 0` is treated as page 1 (as in Pagy).
//! - `last()` is `max(1, ceil(count / per))`, so an empty collection still has
//!   one (empty) page.
//! - `new` is strict about out-of-range pages. Use
//!   [`Pagy::with_overflow`] to clamp to the last page or return an empty
//!   pagy instead.
//! - The `series` window shows the first page, the last page and the current
//!   page plus or minus two pages; skipped runs become one [`SeriesItem::Gap`].
//! - `link_header` returns RFC 8288 links (`first`, `prev`, `next`, `last`)
//!   when there is more than one page.
//!
//! # Limits
//!
//! - Offset pagination only (no keyset/elasticsearch/array pagination).
//! - The series window is fixed at +/- 2 pages (no custom slots yet).
//! - Counts are capped at `u32::MAX` pages.
//!
//! # Axum extractor
//!
//! With `features = ["axum"]`:
//!
//! ```
//! # #[cfg(feature = "axum")]
//! # async fn demo() {
//! use axum::{Router, routing::get};
//! use pagy::{PageQuery, Pagy};
//!
//! async fn list(q: PageQuery) -> String {
//!     let pagy = q.into_pagy(100, 20).unwrap();
//!     format!("page {} of {}", pagy.page(), pagy.last())
//! }
//!
//! let app: Router = Router::new().route("/items", get(list));
//! # let _ = app;
//! # }
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// What to do when the requested page is past the last page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Overflow {
    /// Return [`PagyError::PageOutOfRange`] (the default).
    #[default]
    Error,
    /// Clamp the page to the last page.
    LastPage,
    /// Return an empty pagy (`count = 0`, `page = 1`) with the requested `per`.
    EmptyPage,
}

/// Errors returned when a pagy cannot be built.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PagyError {
    /// `per` was zero.
    #[error("per must be greater than zero")]
    PerZero,
    /// The requested page is past the last page.
    #[error("page {page} is out of range (last page is {last})")]
    PageOutOfRange {
        /// The requested page.
        page: u32,
        /// The last valid page.
        last: u32,
    },
}

/// One element of the navigation series: a page number or a run of skipped pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeriesItem {
    /// A real page number.
    Page(u32),
    /// One or more pages were skipped between the surrounding pages.
    Gap,
}

/// The machine-readable pagination metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagyMeta {
    /// Total number of records.
    pub count: u64,
    /// Current page number (1-based).
    pub page: u32,
    /// Records per page.
    pub per: u32,
    /// Last page number (`max(1, ceil(count / per))`).
    pub last: u32,
    /// Number of records skipped before this page.
    pub offset: u64,
    /// 1-based index of the first record on this page (0 when empty).
    pub from: u64,
    /// 1-based index of the last record on this page (0 when empty).
    pub to: u64,
    /// Previous page number, if any.
    pub prev: Option<u32>,
    /// Next page number, if any.
    pub next: Option<u32>,
}

/// An offset pagination value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pagy {
    count: u64,
    page: u32,
    per: u32,
}

impl Pagy {
    /// Build a pagy with the strict [`Overflow::Error`] behaviour.
    ///
    /// `per == 0` is [`PagyError::PerZero`], `page == 0` is treated as 1, and
    /// `page > last` is [`PagyError::PageOutOfRange`].
    pub fn new(count: u64, page: u32, per: u32) -> Result<Pagy, PagyError> {
        Self::with_overflow(count, page, per, Overflow::Error)
    }

    /// Build a pagy with an explicit overflow policy.
    pub fn with_overflow(
        count: u64,
        page: u32,
        per: u32,
        overflow: Overflow,
    ) -> Result<Pagy, PagyError> {
        if per == 0 {
            return Err(PagyError::PerZero);
        }
        let page = page.max(1);
        let last = last_page(count, per);
        if page > last {
            return match overflow {
                Overflow::Error => Err(PagyError::PageOutOfRange { page, last }),
                Overflow::LastPage => Ok(Pagy {
                    count,
                    page: last,
                    per,
                }),
                Overflow::EmptyPage => Ok(Pagy {
                    count: 0,
                    page: 1,
                    per,
                }),
            };
        }
        Ok(Pagy { count, page, per })
    }

    /// Total number of records.
    pub fn count(&self) -> u64 {
        self.count
    }

    /// Current page number (always >= 1).
    pub fn page(&self) -> u32 {
        self.page
    }

    /// Records per page (always >= 1).
    pub fn per(&self) -> u32 {
        self.per
    }

    /// Last page number: `max(1, ceil(count / per))`, capped at `u32::MAX`.
    pub fn last(&self) -> u32 {
        last_page(self.count, self.per)
    }

    /// Number of records skipped before this page: `(page - 1) * per`.
    pub fn offset(&self) -> u64 {
        (self.page - 1) as u64 * self.per as u64
    }

    /// 1-based index of the first record on this page; 0 when empty.
    pub fn from(&self) -> u64 {
        if self.count == 0 {
            0
        } else {
            self.offset() + 1
        }
    }

    /// 1-based index of the last record on this page; 0 when empty.
    pub fn to(&self) -> u64 {
        if self.count == 0 {
            0
        } else {
            self.offset()
                .saturating_add(self.per as u64)
                .min(self.count)
        }
    }

    /// The previous page number, if the current page is not the first.
    pub fn prev_page(&self) -> Option<u32> {
        if self.page > 1 {
            Some(self.page - 1)
        } else {
            None
        }
    }

    /// The next page number, if the current page is not the last.
    pub fn next_page(&self) -> Option<u32> {
        if self.page < self.last() {
            Some(self.page + 1)
        } else {
            None
        }
    }

    /// True when there are no records (`count == 0`).
    pub fn empty(&self) -> bool {
        self.count == 0
    }

    /// Navigation series with gaps.
    ///
    /// Pages are `{1, last}` plus the window `page - 2 ..= page + 2`, sorted
    /// and de-duplicated. Consecutive pages are emitted as
    /// [`SeriesItem::Page`]; each skipped run becomes one [`SeriesItem::Gap`].
    pub fn series(&self) -> Vec<SeriesItem> {
        let last = self.last();
        let lo = self.page.saturating_sub(2).max(1);
        let hi = self.page.saturating_add(2).min(last);

        let mut pages = Vec::with_capacity(7);
        pages.push(1);
        if lo <= hi {
            for p in lo..=hi {
                pages.push(p);
            }
        }
        pages.push(last);
        pages.sort_unstable();
        pages.dedup();

        let mut out = Vec::with_capacity(pages.len());
        let mut prev: Option<u32> = None;
        for p in pages {
            if let Some(prev) = prev {
                if p > prev.saturating_add(1) {
                    out.push(SeriesItem::Gap);
                }
            }
            out.push(SeriesItem::Page(p));
            prev = Some(p);
        }
        out
    }

    /// Metadata snapshot for JSON responses or template variables.
    pub fn metadata(&self) -> PagyMeta {
        PagyMeta {
            count: self.count,
            page: self.page,
            per: self.per,
            last: self.last(),
            offset: self.offset(),
            from: self.from(),
            to: self.to(),
            prev: self.prev_page(),
            next: self.next_page(),
        }
    }

    /// Build an RFC 8288 `Link` header for this pagy.
    ///
    /// Returns `None` when there is at most one page. Otherwise the links are
    /// `first`, `prev` (when present), `next` (when present) and `last`, in
    /// that order. Each URL is `base_url` with its `page` query parameter set
    /// to the target page, all other query parameters preserved, and any
    /// fragment stripped.
    pub fn link_header(&self, base_url: &str) -> Option<String> {
        let last = self.last();
        if last <= 1 {
            return None;
        }

        let mut links: Vec<(u32, &'static str)> = Vec::with_capacity(4);
        links.push((1, "first"));
        if let Some(prev) = self.prev_page() {
            links.push((prev, "prev"));
        }
        if let Some(next) = self.next_page() {
            links.push((next, "next"));
        }
        links.push((last, "last"));

        let mut header = String::new();
        for (index, (page, rel)) in links.into_iter().enumerate() {
            if index > 0 {
                header.push_str(", ");
            }
            let url = page_url(base_url, page);
            let _ = write!(&mut header, "<{url}>; rel=\"{rel}\"");
        }
        Some(header)
    }
}

fn last_page(count: u64, per: u32) -> u32 {
    if count == 0 {
        return 1;
    }
    let per = u64::from(per.max(1));
    let last = count.div_ceil(per).max(1);
    u32::try_from(last).unwrap_or(u32::MAX)
}

fn page_url(base_url: &str, page: u32) -> String {
    let without_fragment = base_url.split('#').next().unwrap_or("");
    let (path, query) = match without_fragment.split_once('?') {
        Some((path, query)) => (path, query),
        None => (without_fragment, ""),
    };

    let mut serializer = form_urlencoded::Serializer::new(String::new());
    let mut replaced = false;
    for (key, value) in form_urlencoded::parse(query.as_bytes()) {
        if key == "page" {
            if !replaced {
                serializer.append_pair("page", &page.to_string());
                replaced = true;
            }
        } else {
            serializer.append_pair(&key, &value);
        }
    }
    if !replaced {
        serializer.append_pair("page", &page.to_string());
    }
    let encoded = serializer.finish();
    format!("{path}?{encoded}")
}

#[cfg(feature = "axum")]
mod extractor {
    use std::convert::Infallible;

    use axum::extract::FromRequestParts;
    use axum::http::request::Parts;

    use crate::{Pagy, PagyError};

    /// Extractor for `page` and `per` query parameters.
    ///
    /// It never rejects: `page` defaults to 1 and any missing, non-numeric or
    /// zero value becomes 1; `per` is `Some(n)` only for a positive integer
    /// (missing, non-numeric or zero becomes `None`). When a parameter is
    /// repeated, the first value wins.
    ///
    /// ```
    /// use pagy::PageQuery;
    ///
    /// let q = PageQuery::default();
    /// assert_eq!(q.page(), 1);
    /// assert_eq!(q.per(), None);
    /// let pagy = q.into_pagy(50, 20).unwrap();
    /// assert_eq!(pagy.last(), 3);
    /// ```
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct PageQuery {
        page: u32,
        per: Option<u32>,
    }

    impl Default for PageQuery {
        fn default() -> Self {
            PageQuery { page: 1, per: None }
        }
    }

    impl PageQuery {
        /// The requested page, always at least 1.
        pub fn page(&self) -> u32 {
            self.page
        }

        /// The requested page size, if it was a positive integer.
        pub fn per(&self) -> Option<u32> {
            self.per
        }

        /// Build a [`Pagy`] for `count` records using this query.
        ///
        /// `per` falls back to `default_per` when the query did not supply a
        /// valid positive value. Errors follow [`Pagy::new`].
        pub fn into_pagy(&self, count: u64, default_per: u32) -> Result<Pagy, PagyError> {
            Pagy::new(count, self.page, self.per.unwrap_or(default_per))
        }
    }

    impl<S> FromRequestParts<S> for PageQuery
    where
        S: Send + Sync,
    {
        type Rejection = Infallible;

        async fn from_request_parts(
            parts: &mut Parts,
            _state: &S,
        ) -> Result<Self, Self::Rejection> {
            let mut page: Option<u32> = None;
            let mut per: Option<u32> = None;
            let mut saw_per = false;

            if let Some(query) = parts.uri.query() {
                for (key, value) in form_urlencoded::parse(query.as_bytes()) {
                    match key.as_ref() {
                        "page" if page.is_none() => {
                            page = Some(parse_page(&value));
                        }
                        "per" if !saw_per => {
                            saw_per = true;
                            per = parse_per(&value);
                        }
                        _ => {}
                    }
                }
            }

            Ok(PageQuery {
                page: page.unwrap_or(1),
                per,
            })
        }
    }

    fn parse_page(raw: &str) -> u32 {
        match raw.trim().parse::<u32>() {
            Ok(value) if value >= 1 => value,
            _ => 1,
        }
    }

    fn parse_per(raw: &str) -> Option<u32> {
        match raw.trim().parse::<u32>() {
            Ok(value) if value > 0 => Some(value),
            _ => None,
        }
    }
}

#[cfg(feature = "axum")]
pub use extractor::PageQuery;
