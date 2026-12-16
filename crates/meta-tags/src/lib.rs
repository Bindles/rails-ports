#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Meta tag builder shaped like the meta-tags gem.
//!
//! ```
//! use meta_tags::MetaTags;
//!
//! let html = MetaTags::new()
//!     .title("Hello")
//!     .site_name("Bindles")
//!     .description("A port")
//!     .canonical("https://example.test/posts/1")
//!     .open_graph("og:type", "article")
//!     .render();
//! assert!(html.contains("<title>Hello | Bindles</title>"));
//! assert!(html.contains("name=\"description\" content=\"A port\""));
//! ```

/// Metadata for one page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MetaTags {
    title: Option<String>,
    site_name: Option<String>,
    description: Option<String>,
    canonical: Option<String>,
    keywords: Vec<String>,
    robots: Option<String>,
    open_graph: Vec<(String, String)>,
    twitter: Vec<(String, String)>,
}

impl MetaTags {
    /// Create an empty metadata set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the page title used by `full_title` and `render`.
    pub fn title(mut self, title: &str) -> Self {
        self.title = Some(title.to_string());
        self
    }

    /// Set the site name appended as `Title | Site` when a title exists.
    pub fn site_name(mut self, name: &str) -> Self {
        self.site_name = Some(name.to_string());
        self
    }

    /// Set the meta description text.
    pub fn description(mut self, description: &str) -> Self {
        self.description = Some(description.to_string());
        self
    }

    /// Set the canonical document URL.
    pub fn canonical(mut self, url: &str) -> Self {
        self.canonical = Some(url.to_string());
        self
    }

    /// Replace the keyword list, joined with `, ` when rendered.
    pub fn keywords(mut self, keywords: &[&str]) -> Self {
        self.keywords = keywords.iter().map(|word| (*word).to_string()).collect();
        self
    }

    /// Set the robots directive value.
    pub fn robots(mut self, robots: &str) -> Self {
        self.robots = Some(robots.to_string());
        self
    }

    /// Add an Open Graph property or replace its value in place.
    pub fn open_graph(mut self, property: &str, value: &str) -> Self {
        set_pair(&mut self.open_graph, property, value);
        self
    }

    /// Add a Twitter card tag or replace its value in place.
    pub fn twitter(mut self, name: &str, value: &str) -> Self {
        set_pair(&mut self.twitter, name, value);
        self
    }

    /// Title joined with the site name as `Title | Site` when both are set.
    ///
    /// Empty title or site name values are ignored; when both are empty or
    /// unset this returns `None`.
    pub fn full_title(&self) -> Option<String> {
        match (&self.title, &self.site_name) {
            (Some(title), Some(site)) if !title.is_empty() && !site.is_empty() => {
                Some(format!("{title} | {site}"))
            }
            (Some(title), _) if !title.is_empty() => Some(title.clone()),
            (_, Some(site)) if !site.is_empty() => Some(site.clone()),
            _ => None,
        }
    }

    /// Remove one field. Keys: `title`, `site_name`, `description`, `canonical`,
    /// `keywords`, `robots`, or an exact `og:*` / `twitter:*` key.
    pub fn remove(&mut self, key: &str) -> bool {
        match key {
            "title" => self.title.take().is_some(),
            "site_name" => self.site_name.take().is_some(),
            "description" => self.description.take().is_some(),
            "canonical" => self.canonical.take().is_some(),
            "keywords" => {
                let had_keywords = !self.keywords.is_empty();
                self.keywords.clear();
                had_keywords
            }
            "robots" => self.robots.take().is_some(),
            other if other.starts_with("og:") => remove_pair(&mut self.open_graph, other),
            other if other.starts_with("twitter:") => remove_pair(&mut self.twitter, other),
            _ => false,
        }
    }

    /// Render the tags as HTML lines.
    pub fn render(&self) -> String {
        let mut lines: Vec<String> = Vec::new();
        if let Some(title) = self.full_title() {
            lines.push(format!("<title>{}</title>", escape_html(&title)));
        }
        if let Some(description) = &self.description {
            lines.push(format!(
                "<meta name=\"description\" content=\"{}\">",
                escape_html(description)
            ));
        }
        if !self.keywords.is_empty() {
            let keywords = self.keywords.join(", ");
            lines.push(format!(
                "<meta name=\"keywords\" content=\"{}\">",
                escape_html(&keywords)
            ));
        }
        if let Some(robots) = &self.robots {
            lines.push(format!(
                "<meta name=\"robots\" content=\"{}\">",
                escape_html(robots)
            ));
        }
        if let Some(canonical) = &self.canonical {
            lines.push(format!(
                "<link rel=\"canonical\" href=\"{}\">",
                escape_html(canonical)
            ));
        }
        for (property, value) in &self.open_graph {
            lines.push(format!(
                "<meta property=\"{}\" content=\"{}\">",
                escape_html(property),
                escape_html(value)
            ));
        }
        for (name, value) in &self.twitter {
            lines.push(format!(
                "<meta name=\"{}\" content=\"{}\">",
                escape_html(name),
                escape_html(value)
            ));
        }
        lines.join("\n")
    }
}

fn set_pair(pairs: &mut Vec<(String, String)>, key: &str, value: &str) {
    if let Some(pair) = pairs.iter_mut().find(|(name, _)| name == key) {
        pair.1 = value.to_string();
    } else {
        pairs.push((key.to_string(), value.to_string()));
    }
}

fn remove_pair(pairs: &mut Vec<(String, String)>, key: &str) -> bool {
    let before = pairs.len();
    pairs.retain(|(name, _)| name != key);
    pairs.len() < before
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            other => out.push(other),
        }
    }
    out
}
