use storyloom_core::{Action, Engine, Story, UiKind, UiLayout};
const STORY: &str = r#"scene start|archive
set found|2
ui grid|2
ui-style #102030|#f4e8d0|#78d0c0|110
widget label|heading|Tide notebook
widget progress|meter|found|3|Evidence recovered
widget choice|inspect|1|Inspect record
widget slider|depth|2|2|Select water mark
screen Archive|Read the clues.
choice Inspect|inspect
choice High|high
choice Low|low
scene inspect|archive
say Clerk|Inspect.
end
scene high|archive
say Clerk|High.
end
scene low|archive
say Clerk|Low.
end"#;
#[test]
fn shared_grid_widget_layout_and_choice_journal() {
    let mut e = Engine::new(Story::parse(STORY).unwrap()).unwrap();
    let ui = e.ui().unwrap();
    assert_eq!(ui.layout, UiLayout::Grid(2));
    let items = e.ui_items();
    assert_eq!(items.len(), 4);
    assert_eq!(items[1].kind, UiKind::Progress("found".into(), 3));
    assert_eq!(items[1].value, 2);
    assert_eq!(items[3].kind, UiKind::Slider(1, 2));
    assert!(items[0].rect.x < items[1].rect.x);
    assert!(items[0].rect.y < items[2].rect.y);
    let wire = e.ui_wire();
    assert!(wire.contains("Tide notebook"));
    assert!(wire.contains("#102030"));
    e.apply(Action::Choose(2)).unwrap();
    assert!(e.ui().is_none());
    let saved = e.save();
    e.rollback().unwrap();
    assert_eq!(e.ui_wire(), wire);
    e.apply(Action::Choose(2)).unwrap();
    assert_eq!(e.save(), saved);
}
#[test]
fn anchored_ui_and_dialogue_advance() {
    let source = r#"scene start|room
ui anchor
widget image|map|chart|Tide map
place map|0|0|400|1000
widget advance|next|Continue
place next|500|500|500|500
say Clerk|Look at the chart.
end"#;
    let mut e = Engine::new(Story::parse(source).unwrap()).unwrap();
    assert_eq!(e.ui_items()[0].rect.w, 400);
    assert_eq!(e.ui_items()[0].kind, UiKind::Image("chart".into()));
    assert_eq!(e.ui_items()[1].kind, UiKind::Advance);
    e.apply(Action::Advance).unwrap();
    assert!(e.ui().is_none());
}
#[test]
fn rejects_invalid_layout_actions_and_metadata() {
    for commands in [
        "ui grid|0\nwidget choice|a|1|A",
        "ui column\nwidget choice|a|17|A",
        "ui column\nwidget label|bad/id|A\nwidget choice|a|1|A",
        "ui column\nwidget choice|a|1|A\nwidget choice|a|1|B",
        "ui column\nwidget choice|a|1|A\nwidget choice|b|1|B",
        "ui column\nwidget slider|a|1|2|Pick",
        "ui column\nwidget progress|p|x|0|Meter\nwidget choice|a|1|A",
        "ui column\nui-style red|#ffffff|#000000|100\nwidget choice|a|1|A",
        "ui column\nui-style #000000|#ffffff|#000000|999\nwidget choice|a|1|A",
        "ui anchor\nwidget choice|a|1|A",
        "ui anchor\nwidget choice|a|1|A\nplace a|999|0|50|10",
        "ui anchor\nwidget choice|a|1|A\nplace a|0|0|600|600\nwidget label|b|B\nplace b|500|500|100|100",
        "ui column\nwidget label|a|No choice",
        "widget choice|a|1|A",
        "ui column\nwidget advance|a|Continue",
        "ui row\nwidget choice|a|1|A\nplace a|0|0|100|100",
        "ui anchor\nwidget choice|a|1|A\nplace missing|0|0|100|100",
    ] {
        let source = format!("scene start|room\n{commands}\nchoice A|done\nscene done|room\nend");
        assert!(
            Story::parse(&source).and_then(Engine::new).is_err(),
            "{commands}"
        );
    }
}

#[test]
fn row_column_anchor_and_end_views_use_bounded_cells() {
    for layout in ["row", "column", "grid|3"] {
        let source = format!(
            "scene start|room\nui {layout}\nwidget label|a|A\nwidget advance|b|Continue\nsay Clerk|Hi\nend"
        );
        let mut e = Engine::new(Story::parse(&source).unwrap()).unwrap();
        let wire = e.ui_wire();
        assert!(wire.contains("advance|b"));
        assert!(wire.contains("label|a"));
        e.apply(Action::Advance).unwrap();
        assert!(e.ui_wire().is_empty());
        assert!(e.ui_items().is_empty());
    }
    // Disjoint anchor pairs on both axes, in either order.
    for (a, b) in [
        ("700|0|200|200", "0|0|200|200"),
        ("0|0|200|200", "700|0|200|200"),
        ("0|700|200|200", "0|0|200|200"),
        ("0|0|200|200", "0|700|200|200"),
    ] {
        let source = format!(
            "scene start|room\nui anchor\nwidget label|a|A\nplace a|{a}\nwidget image|b|map|Map\nplace b|{b}\nend"
        );
        let e = Engine::new(Story::parse(&source).unwrap()).unwrap();
        assert!(e.ui_wire().contains("image|b"));
    }
    let e = Engine::new(
        Story::parse("scene start|room\nui column\nwidget progress|p|missing|5|P\nend").unwrap(),
    )
    .unwrap();
    assert_eq!(e.ui_items()[0].value, 0);
}
#[test]
fn every_layout_bound_and_invalid_field_is_rejected() {
    let rejected = [
        "ui other|2",
        "ui grid|no",
        "ui column\nwidget image|a|bad/x|Image",
        "ui column\nwidget progress|a|bad/x|2|Progress",
        "ui column\nwidget progress|a|x|oops|Progress",
        "ui column\nwidget slider|a|1|1|Slider",
        "ui column\nwidget slider|a|16|2|Slider",
        "ui column\nwidget slider|a|1|oops|Slider",
        "ui column\nwidget choice|a|no|Choice",
        "ui column\nwidget invented|x|X",
        "ui column\nwidget x",
        "ui column\nui-style #fff|#ffffff|#000000|100",
        "ui column\nui-style #zzzzzz|#ffffff|#000000|100",
        "ui column\nui-style #000000|#ffffff|#000000|50",
        "ui column\nui-style #000000|#ffffff|#000000|oops",
        "ui-style #000000|#ffffff|#000000|100",
        "place a|0|0|100|100",
        "ui row\nwidget label|a|A\nplace a|0|0|100|100",
        "ui anchor\nwidget label|a|A\nplace a|0|0|100|100\nplace a|0|0|200|200",
        "ui anchor\nwidget label|a|A\nplace a|0|0|100|3",
        "ui anchor\nwidget label|a|A\nplace a|950|0|100|100",
        "ui anchor\nwidget label|a|A\nplace a|0|950|100|100",
        "ui anchor\nwidget label|a|A\nplace a|x|0|100|100",
        "ui column",
        "ui unknown",
        "ui column\nwidget advance|a|Go\nwidget advance|b|Go",
        "ui column\nwidget choice|a|1|A",
        "ui column\nwidget slider|a|1|2|A",
    ];
    for commands in rejected {
        let source = format!("scene start|room\n{commands}\nsay A|Dialogue\nend");
        assert!(
            Story::parse(&source).and_then(Engine::new).is_err(),
            "{commands}"
        );
    }
    for (layout, count) in [("row", 5), ("column", 9), ("grid|4", 17)] {
        let items = (0..count)
            .map(|i| format!("widget label|a{i}|Label\n"))
            .collect::<String>();
        let source = format!("scene start|room\nui {layout}\n{items}end");
        assert!(Story::parse(&source).and_then(Engine::new).is_err());
    }
    let over = format!(
        "scene start|room\nui column\nwidget label|label|{}\nend",
        "a".repeat(257)
    );
    assert!(Story::parse(&over).is_err());
    for layout in ["grid|4", "column"] {
        let labels = if layout == "column" { 7 } else { 3 };
        let items = (0..labels)
            .map(|i| format!("widget label|a{i}|Label\n"))
            .collect::<String>();
        let source = format!(
            "scene start|room\nui {layout}\n{items}widget slider|s|1|2|Slider\nchoice A|end\nchoice B|end\nscene end|room\nend"
        );
        assert!(Story::parse(&source).and_then(Engine::new).is_err());
    }
}

#[test]
fn conditional_passive_widgets_replay_without_hiding_actions() {
    let source = "scene start|room\nset found|yes\nui column\nwidget-if found|yes|label|clue|Found\nwidget-if found|no|label|absent|Missing\nwidget advance|a|Go\nsay A|Hi\nend";
    let mut e = Engine::new(Story::parse(source).unwrap()).unwrap();
    let wire = e.ui_wire();
    assert!(wire.contains("label|clue"));
    assert!(!wire.contains("absent"));
    e.apply(Action::Advance).unwrap();
    e.rollback().unwrap();
    assert_eq!(e.ui_wire(), wire);
    for cmd in [
        "widget-if",
        "widget-if key",
        "widget-if key|yes",
        "ui column\nwidget-if bad/id|yes|label|a|A",
        "ui column\nwidget-if key||label|a|A",
        "ui column\nwidget-if key|yes|advance|a|A",
        "widget-if key|yes|label|a|A",
        "ui anchor\nwidget-if key|yes|label|a|A",
    ] {
        let source = format!("scene start|room\n{cmd}\nend");
        assert!(Story::parse(&source).and_then(Engine::new).is_err());
    }
}
