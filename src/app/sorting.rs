use crate::hyprland::{KeyBindEntry, SearchOptions};
use crate::ui::{SortColumn, SortState};

pub fn filter_and_sort(
    entries: &[KeyBindEntry],
    search_query: &str,
    search_options: SearchOptions,
    submap: Option<&str>,
    active: Option<&str>,
    sort_column: SortColumn,
    sort_state: SortState,
) -> Vec<usize> {
    let query = search_query.to_lowercase();
    let mut rows: Vec<_> = (0..entries.len())
        .filter(|&i| {
            let entry = &entries[i];
            submap.is_none_or(|name| entry.applies_to(name))
                && entry.matches(&query, search_options)
        })
        .collect();

    if sort_state == SortState::None {
        if submap.is_none()
            && let Some(name) = active
        {
            rows.sort_by_key(|&i| !entries[i].applies_to(name));
        }
    } else {
        rows.sort_by(|&i, &j| {
            let (a, b) = (&entries[i], &entries[j]);
            let order = match sort_column {
                SortColumn::Description => a.description.cmp(&b.description),
                SortColumn::Keybind => (&a.modifiers, &a.key).cmp(&(&b.modifiers, &b.key)),
                SortColumn::Command => a.command.cmp(&b.command),
                SortColumn::Submap => a.submap_label().cmp(b.submap_label()),
            };
            if sort_state == SortState::Descending {
                order.reverse()
            } else {
                order
            }
        });
    }
    rows
}

pub fn next_sort_state(
    current_column: SortColumn,
    clicked_column: SortColumn,
    current_state: SortState,
) -> (SortColumn, SortState) {
    if current_column == clicked_column {
        let next_state = match current_state {
            SortState::Ascending => SortState::Descending,
            SortState::Descending => SortState::None,
            SortState::None => SortState::Ascending,
        };
        (clicked_column, next_state)
    } else {
        (clicked_column, SortState::Ascending)
    }
}
