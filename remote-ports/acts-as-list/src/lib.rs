//! A Rust port of the [`acts_as_list`](https://github.com/brendon/acts_as_list) gem.
//!
//! [`List`] keeps items in a dense order with 1-based positions. Moving,
//! inserting and removing keep the positions free of gaps. [`ScopedLists`]
//! holds one independent list per scope, like the gem's `scope:` option.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::HashMap;
use std::hash::Hash;

/// An ordered list with dense, 1-based positions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct List<Id> {
    items: Vec<Id>,
}

impl<Id> Default for List<Id> {
    fn default() -> Self {
        Self { items: Vec::new() }
    }
}

impl<Id> List<Id> {
    /// Creates an empty list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the number of items.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns true when the list is empty.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Returns the items from top to bottom.
    pub fn items(&self) -> &[Id] {
        &self.items
    }

    /// Returns the first item, the top of the list.
    pub fn first(&self) -> Option<&Id> {
        self.items.first()
    }

    /// Returns the last item, the bottom of the list.
    pub fn last(&self) -> Option<&Id> {
        self.items.last()
    }

    /// Returns the item at a 1-based position. Position 0 returns `None`.
    pub fn item_at(&self, position: usize) -> Option<&Id> {
        position
            .checked_sub(1)
            .and_then(|index| self.items.get(index))
    }
}

impl<Id: PartialEq> List<Id> {
    fn index_of(&self, id: &Id) -> Option<usize> {
        self.items.iter().position(|item| item == id)
    }

    /// Returns the 1-based position of an item.
    pub fn position(&self, id: &Id) -> Option<usize> {
        self.index_of(id).map(|index| index + 1)
    }

    /// Returns true when the item is in the list.
    pub fn contains(&self, id: &Id) -> bool {
        self.index_of(id).is_some()
    }

    /// Returns true when the item is at the top.
    pub fn is_first(&self, id: &Id) -> bool {
        self.position(id) == Some(1)
    }

    /// Returns true when the item is at the bottom.
    pub fn is_last(&self, id: &Id) -> bool {
        self.position(id) == Some(self.items.len())
    }

    /// Adds an item at the bottom and returns its position.
    ///
    /// An item that is already in the list moves to the bottom.
    pub fn push(&mut self, id: Id) -> usize {
        if let Some(index) = self.index_of(&id) {
            self.items.remove(index);
        }
        self.items.push(id);
        self.items.len()
    }

    /// Inserts an item at a 1-based position and returns that position.
    ///
    /// Position 0 becomes 1. A position past the end becomes the new bottom.
    /// An item that is already in the list moves to the new position.
    pub fn insert(&mut self, id: Id, position: usize) -> usize {
        if let Some(index) = self.index_of(&id) {
            self.items.remove(index);
        }
        let position = if position == 0 {
            1
        } else {
            position.min(self.items.len() + 1)
        };
        self.items.insert(position - 1, id);
        position
    }

    /// Removes an item and closes the gap. Returns the old 1-based position.
    pub fn remove(&mut self, id: &Id) -> Option<usize> {
        let index = self.index_of(id)?;
        self.items.remove(index);
        Some(index + 1)
    }

    /// Moves an item one place up. The top item stays at position 1.
    pub fn move_higher(&mut self, id: &Id) -> Option<usize> {
        let index = self.index_of(id)?;
        if index > 0 {
            self.items.swap(index, index - 1);
            Some(index)
        } else {
            Some(1)
        }
    }

    /// Moves an item one place down. The bottom item stays at the bottom.
    pub fn move_lower(&mut self, id: &Id) -> Option<usize> {
        let index = self.index_of(id)?;
        if index + 1 < self.items.len() {
            self.items.swap(index, index + 1);
            Some(index + 2)
        } else {
            Some(self.items.len())
        }
    }

    /// Moves an item to position 1.
    pub fn move_to_top(&mut self, id: &Id) -> Option<usize> {
        let index = self.index_of(id)?;
        let item = self.items.remove(index);
        self.items.insert(0, item);
        Some(1)
    }

    /// Moves an item to the bottom.
    pub fn move_to_bottom(&mut self, id: &Id) -> Option<usize> {
        let index = self.index_of(id)?;
        let item = self.items.remove(index);
        self.items.push(item);
        Some(self.items.len())
    }

    /// Returns the item directly above `id`.
    pub fn higher(&self, id: &Id) -> Option<&Id> {
        let index = self.index_of(id)?;
        index.checked_sub(1).and_then(|above| self.items.get(above))
    }

    /// Returns the item directly below `id`.
    pub fn lower(&self, id: &Id) -> Option<&Id> {
        let index = self.index_of(id)?;
        self.items.get(index + 1)
    }

    /// Returns the items above `id`, from the top to the item just above it.
    pub fn above(&self, id: &Id) -> Option<&[Id]> {
        let index = self.index_of(id)?;
        Some(&self.items[..index])
    }

    /// Returns the items below `id`, in order.
    pub fn below(&self, id: &Id) -> Option<&[Id]> {
        let index = self.index_of(id)?;
        Some(&self.items[index + 1..])
    }
}

/// Independent lists keyed by a scope, like `acts_as_list scope: :todo_list`.
#[derive(Clone, Debug)]
pub struct ScopedLists<Scope, Id> {
    lists: HashMap<Scope, List<Id>>,
}

impl<Scope, Id> Default for ScopedLists<Scope, Id> {
    fn default() -> Self {
        Self {
            lists: HashMap::new(),
        }
    }
}

impl<Scope, Id> ScopedLists<Scope, Id>
where
    Scope: Eq + Hash,
{
    /// Creates an empty set of scoped lists.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the list for a scope, creating an empty list when needed.
    pub fn list_mut(&mut self, scope: Scope) -> &mut List<Id> {
        self.lists.entry(scope).or_default()
    }

    /// Returns the list for a scope without creating it.
    pub fn get(&self, scope: &Scope) -> Option<&List<Id>> {
        self.lists.get(scope)
    }

    /// Returns the number of scopes that have a list.
    pub fn scope_count(&self) -> usize {
        self.lists.len()
    }
}
