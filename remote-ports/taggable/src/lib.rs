//! A Rust port of the [`acts-as-taggable-on`](https://github.com/mbleigh/acts-as-taggable-on) gem.
//!
//! [`TagList`] parses and normalizes tag lists. [`Taggings`] keeps tag lists
//! per taggable and context, with counts and simple `tagged_with` queries.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Parsing and matching options for tag lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagOptions {
    /// Characters that separate tags. Defaults to a comma.
    pub delimiters: Vec<char>,
    /// Store and return tags in lowercase. Defaults to false.
    pub force_lowercase: bool,
    /// Match tags by exact case. Defaults to false (case-insensitive).
    pub strict_case: bool,
}

impl Default for TagOptions {
    fn default() -> Self {
        Self {
            delimiters: vec![','],
            force_lowercase: false,
            strict_case: false,
        }
    }
}

impl TagOptions {
    /// Creates the default options: comma delimiter, case kept, case-insensitive match.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the delimiter characters.
    pub fn with_delimiters(mut self, delimiters: &[char]) -> Self {
        self.delimiters = delimiters.to_vec();
        self
    }

    /// Stores and returns tags in lowercase.
    pub fn force_lowercase(mut self) -> Self {
        self.force_lowercase = true;
        self
    }

    /// Matches tags by exact case.
    pub fn strict_case(mut self) -> Self {
        self.strict_case = true;
        self
    }
}

fn tokenize<'a>(input: &'a str, options: &TagOptions) -> Vec<&'a str> {
    input
        .split(|character: char| options.delimiters.contains(&character))
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect()
}

fn normalize(tag: &str, options: &TagOptions) -> String {
    let tag = tag.trim();
    if options.force_lowercase {
        tag.to_lowercase()
    } else {
        tag.to_string()
    }
}

fn match_key(tag: &str, options: &TagOptions) -> String {
    if options.strict_case {
        tag.to_string()
    } else {
        tag.to_lowercase()
    }
}

/// An ordered list of unique tags.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TagList {
    tags: Vec<String>,
}

impl TagList {
    /// Creates an empty tag list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Parses a tag list with the default options.
    pub fn parse(input: &str) -> Self {
        Self::parse_with(input, &TagOptions::default())
    }

    /// Parses a tag list with explicit options.
    pub fn parse_with(input: &str, options: &TagOptions) -> Self {
        let mut list = Self::new();
        let _ = list.add(input, options);
        list
    }

    /// Returns the tags in order.
    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    /// Returns the number of tags.
    pub fn len(&self) -> usize {
        self.tags.len()
    }

    /// Returns true when the list has no tags.
    pub fn is_empty(&self) -> bool {
        self.tags.is_empty()
    }

    /// Returns the tags and drops the list.
    pub fn into_tags(self) -> Vec<String> {
        self.tags
    }

    /// Returns true when a tag is in the list, with the default options.
    pub fn contains(&self, tag: &str) -> bool {
        self.contains_with(tag, &TagOptions::default())
    }

    /// Returns true when a tag is in the list.
    pub fn contains_with(&self, tag: &str, options: &TagOptions) -> bool {
        let wanted = normalize(tag, options);
        if wanted.is_empty() {
            return false;
        }
        let key = match_key(&wanted, options);
        self.tags
            .iter()
            .any(|existing| match_key(existing, options) == key)
    }

    /// Parses `input` and adds tags that are not already present.
    ///
    /// Returns the number of tags added.
    pub fn add(&mut self, input: &str, options: &TagOptions) -> usize {
        let mut keys: BTreeSet<String> = self
            .tags
            .iter()
            .map(|tag| match_key(tag, options))
            .collect();
        let mut added = 0;
        for raw in tokenize(input, options) {
            let tag = normalize(raw, options);
            if tag.is_empty() {
                continue;
            }
            if keys.insert(match_key(&tag, options)) {
                self.tags.push(tag);
                added += 1;
            }
        }
        added
    }

    /// Removes the tags named in `input`. Returns the number of tags removed.
    pub fn remove(&mut self, input: &str, options: &TagOptions) -> usize {
        let before = self.tags.len();
        let keys: BTreeSet<String> = tokenize(input, options)
            .into_iter()
            .map(|raw| normalize(raw, options))
            .filter(|tag| !tag.is_empty())
            .map(|tag| match_key(&tag, options))
            .collect();
        self.tags
            .retain(|tag| !keys.contains(&match_key(tag, options)));
        before - self.tags.len()
    }
}

impl fmt::Display for TagList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.tags.join(", "))
    }
}

/// One tag and its use count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagCount {
    /// The displayed tag name.
    pub name: String,
    /// Number of taggables that carry the tag in this context.
    pub count: usize,
}

/// How a `tagged_with` query matches several tags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TagMatch {
    /// Match a taggable that has at least one of the tags.
    Any,
    /// Match a taggable that has every tag.
    All,
}

/// In-memory taggings: one tag list per taggable and context.
#[derive(Clone, Debug)]
pub struct Taggings {
    options: TagOptions,
    entries: BTreeMap<(String, String), TagList>,
}

impl Default for Taggings {
    fn default() -> Self {
        Self::new(TagOptions::default())
    }
}

impl Taggings {
    /// Creates an empty store with explicit options.
    pub fn new(options: TagOptions) -> Self {
        Self {
            options,
            entries: BTreeMap::new(),
        }
    }

    /// Returns the options.
    pub fn options(&self) -> &TagOptions {
        &self.options
    }

    /// Replaces the tag list of one taggable in one context.
    ///
    /// An empty input removes the entry.
    pub fn set(&mut self, taggable: &str, context: &str, input: &str) {
        let key = entry_key(taggable, context);
        let list = TagList::parse_with(input, &self.options);
        if list.is_empty() {
            let _ = self.entries.remove(&key);
        } else {
            let _ = self.entries.insert(key, list);
        }
    }

    /// Adds tags to one taggable in one context. Returns the number added.
    pub fn add(&mut self, taggable: &str, context: &str, input: &str) -> usize {
        let key = entry_key(taggable, context);
        let options = &self.options;
        if let Some(list) = self.entries.get_mut(&key) {
            return list.add(input, options);
        }
        let list = TagList::parse_with(input, options);
        let added = list.len();
        if added > 0 {
            let _ = self.entries.insert(key, list);
        }
        added
    }

    /// Removes tags from one taggable in one context. Returns the number removed.
    ///
    /// An entry with no tags left is removed.
    pub fn remove(&mut self, taggable: &str, context: &str, input: &str) -> usize {
        let key = entry_key(taggable, context);
        let options = &self.options;
        let Some(list) = self.entries.get_mut(&key) else {
            return 0;
        };
        let removed = list.remove(input, options);
        let empty = list.is_empty();
        if empty {
            let _ = self.entries.remove(&key);
        }
        removed
    }

    /// Returns the tags of one taggable in one context.
    pub fn tags(&self, taggable: &str, context: &str) -> &[String] {
        match self.entries.get(&entry_key(taggable, context)) {
            Some(list) => list.tags(),
            None => &[],
        }
    }

    /// Returns all tag counts in a context, most used first, then by name.
    pub fn counts(&self, context: &str) -> Vec<TagCount> {
        let mut counts: BTreeMap<String, TagCount> = BTreeMap::new();
        for ((_, entry_context), list) in &self.entries {
            if entry_context.as_str() != context {
                continue;
            }
            for tag in list.tags() {
                let key = match_key(tag, &self.options);
                counts
                    .entry(key)
                    .and_modify(|count| count.count += 1)
                    .or_insert_with(|| TagCount {
                        name: tag.clone(),
                        count: 1,
                    });
            }
        }
        let mut result: Vec<TagCount> = counts.into_values().collect();
        result.sort_by(|left, right| {
            Reverse(left.count)
                .cmp(&Reverse(right.count))
                .then_with(|| left.name.cmp(&right.name))
        });
        result
    }

    /// Returns the most used tag counts in a context, then by name.
    pub fn most_used(&self, context: &str, limit: usize) -> Vec<TagCount> {
        let mut counts = self.counts(context);
        counts.truncate(limit);
        counts
    }

    /// Returns the least used tag counts in a context, then by name.
    pub fn least_used(&self, context: &str, limit: usize) -> Vec<TagCount> {
        let mut counts = self.counts(context);
        counts.sort_by(|left, right| {
            left.count
                .cmp(&right.count)
                .then_with(|| left.name.cmp(&right.name))
        });
        counts.truncate(limit);
        counts
    }

    /// Returns the taggable keys in a context that match `tags`.
    ///
    /// With [`TagMatch::All`] an empty tag slice matches nothing. With
    /// `exclude` true the result is the taggables that do not match.
    pub fn tagged_with(
        &self,
        context: &str,
        tags: &[&str],
        mode: TagMatch,
        exclude: bool,
    ) -> Vec<String> {
        let wanted: Vec<String> = tags
            .iter()
            .map(|tag| match_key(tag.trim(), &self.options))
            .collect();
        let mut result = Vec::new();
        for ((taggable, entry_context), list) in &self.entries {
            if entry_context.as_str() != context {
                continue;
            }
            let keys: Vec<String> = list
                .tags()
                .iter()
                .map(|tag| match_key(tag, &self.options))
                .collect();
            let matches = match mode {
                TagMatch::Any => wanted.iter().any(|tag| keys.contains(tag)),
                TagMatch::All => !wanted.is_empty() && wanted.iter().all(|tag| keys.contains(tag)),
            };
            let include = if exclude { !matches } else { matches };
            if include {
                result.push(taggable.clone());
            }
        }
        result
    }
}

fn entry_key(taggable: &str, context: &str) -> (String, String) {
    (taggable.to_string(), context.to_string())
}
