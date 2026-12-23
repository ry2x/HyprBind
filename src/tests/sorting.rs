use crate::{
    app::sorting::{filter_and_sort, next_sort_state},
    hyprland::{
        SearchOptions,
        parser::{parse_binds_output, submap_name},
    },
    ui::{SortColumn, SortState},
};

#[test]
fn filtering_keeps_universal_entries_and_prioritizes_active_submap() -> serde_json::Result<()> {
    let bindings = parse_binds_output(include_str!("fixtures/binds.json"))?;
    let rows = |submap, active| {
        filter_and_sort(
            &bindings.entries,
            "",
            SearchOptions::default(),
            submap,
            active,
            SortColumn::Keybind,
            SortState::None,
        )
    };
    assert_eq!(rows(Some(submap_name("default\n")), None), [0, 2]);
    assert_eq!(rows(Some("resize"), None), [1, 2]);
    assert_eq!(rows(None, Some("resize")), [1, 2, 0]);
    assert_eq!(rows(None, None), [0, 1, 2]);
    Ok(())
}

#[test]
fn search_targets_and_sorting() -> serde_json::Result<()> {
    let bindings = parse_binds_output(include_str!("fixtures/binds.json"))?;
    let rows = |query, options, order| {
        filter_and_sort(
            &bindings.entries,
            query,
            options,
            None,
            None,
            SortColumn::Submap,
            order,
        )
    };
    let mut opts = SearchOptions::default();
    assert_eq!(rows("", opts, SortState::Ascending), [0, 2, 1]);
    assert_eq!(rows("", opts, SortState::Descending), [1, 2, 0]);
    assert_eq!(rows("CoDe:28", opts, SortState::None), [1]);
    opts.command = false;
    assert_eq!(rows("RESIZE", opts, SortState::None), [1]);
    opts.submap = false;
    assert_eq!(rows("RESIZE", opts, SortState::None), [] as [usize; 0]);
    assert_eq!(
        next_sort_state(
            SortColumn::Submap,
            SortColumn::Submap,
            SortState::Descending
        ),
        (SortColumn::Submap, SortState::None)
    );
    Ok(())
}
