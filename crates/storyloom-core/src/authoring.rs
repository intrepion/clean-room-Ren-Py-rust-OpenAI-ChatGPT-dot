//! Read-only structural analysis. This deliberately does not simulate conditions.
use super::{Command, Story, UiKind};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write;

// Arbitrary authored UTF-8 strings are hex encoded, independent of tab/newline
// delimiters; scene IDs and locale identifiers are already parser validated.
fn hex(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len() * 2);
    for byte in text.bytes() {
        write!(encoded, "{byte:02x}").expect("writing to String cannot fail");
    }
    encoded
}

struct Edge<'a> {
    target: &'a str,
    kind: &'static str,
    label: String,
}

impl Story {
    /// Stable, deduplicated asset references from validated source. All scene
    /// and conditional references count; a declaration need not be reachable.
    /// Rig declarations count even if no route displays their layers.
    pub fn author_asset_wire(&self) -> String {
        let mut refs = BTreeSet::new();
        for scene in self.scenes.values() {
            refs.insert(("background", scene.bg.as_str(), ""));
            for command in &scene.commands {
                match command {
                    Command::Show(_, sprite) => {
                        refs.insert(("sprite", sprite.character.as_str(), sprite.pose.as_str()));
                    }
                    Command::Play(_, asset) => {
                        refs.insert(("audio", asset.as_str(), ""));
                    }
                    Command::Video(cue) => {
                        refs.insert(("video", cue.asset.as_str(), ""));
                        refs.insert(("background", cue.poster.as_str(), ""));
                    }
                    Command::Widget(widget) | Command::WidgetIf(_, _, widget) => {
                        if let UiKind::Image(asset) = &widget.kind {
                            refs.insert(("background", asset.as_str(), ""));
                        }
                    }
                    Command::UseUi(name) => {
                        for asset in self.ui_templates[name].image_assets() {
                            refs.insert(("background", asset, ""));
                        }
                    }
                    _ => {}
                }
            }
        }
        for (character, pose) in self.rig_library.layer_assets() {
            refs.insert(("sprite", character, pose));
        }
        let mut output = String::new();
        for (kind, id, pose) in refs {
            writeln!(output, "{kind}\t{id}\t{pose}").expect("writing to String cannot fail");
        }
        output
    }

    /// Bounded wire summary of parser-validated scene routes and translatable text.
    /// Potential reachability includes every choice, conditional and unconditional
    /// jump. An unreachable scene has no structural path from start. A reachable
    /// result is not proof that its conditions can hold at runtime.
    ///
    /// Records separated by newlines; fields by tabs:
    /// L locale; S id background one-based-line reachable(0/1) ending(0/1);
    /// E origin target kind hex-label; T hex-key comma-separated-covered-locales.
    /// This is authoring metadata, not executable source or a saved game.
    pub fn authoring_wire(&self) -> String {
        let mut edges = BTreeMap::new();
        let mut text = BTreeSet::new();
        for (id, scene) in &self.scenes {
            let mut outgoing = Vec::new();
            for command in &scene.commands {
                match command {
                    Command::Go(target) => outgoing.push(Edge {
                        target,
                        kind: "jump",
                        label: "Continue".into(),
                    }),
                    Command::Call(target) => outgoing.push(Edge {
                        target,
                        kind: "call",
                        label: "Call scene".into(),
                    }),
                    Command::When(key, value, target) => outgoing.push(Edge {
                        target,
                        kind: "conditional",
                        label: format!("{key} = {value}"),
                    }),
                    Command::WhenNum(key, comparison, value, target) => outgoing.push(Edge {
                        target,
                        kind: "conditional",
                        label: format!("{key} {comparison:?} {value}"),
                    }),
                    Command::Choices(choices) => {
                        for choice in choices {
                            outgoing.push(Edge {
                                target: &choice.target,
                                kind: "choice",
                                label: choice.text.clone(),
                            });
                            text.insert(choice.text.as_str());
                        }
                    }
                    Command::Say(speaker, line)
                    | Command::SayRich(speaker, line, _)
                    | Command::Screen(speaker, line) => {
                        text.extend([speaker.as_str(), line.as_str()]);
                    }
                    Command::SayFormat(speaker, _) => {
                        text.insert(speaker.as_str());
                    }
                    Command::UseUi(name) => {
                        text.extend(self.ui_templates[name].translatable_labels());
                    }
                    Command::Widget(widget) | Command::WidgetIf(_, _, widget) => {
                        text.extend(widget.translatable_label());
                    }
                    Command::Video(video) => {
                        text.insert(video.caption.as_str());
                    }
                    _ => {}
                }
            }
            edges.insert(id.as_str(), outgoing);
        }
        let mut reached = BTreeSet::from(["start"]);
        let mut frontier = VecDeque::from(["start"]);
        while let Some(node) = frontier.pop_front() {
            for edge in &edges[node] {
                if reached.insert(edge.target) {
                    frontier.push_back(edge.target);
                }
            }
        }
        let mut output = String::new();
        for locale in self.translations.keys() {
            writeln!(output, "L\t{locale}").expect("writing to String cannot fail");
        }
        for (id, scene) in &self.scenes {
            writeln!(
                output,
                "S\t{id}\t{}\t{}\t{}\t{}",
                scene.bg,
                scene.line,
                u8::from(reached.contains(id.as_str())),
                u8::from(matches!(scene.commands.last(), Some(Command::End)))
            )
            .expect("writing to String cannot fail");
            for edge in &edges[id.as_str()] {
                writeln!(
                    output,
                    "E\t{id}\t{}\t{}\t{}",
                    edge.target,
                    edge.kind,
                    hex(&edge.label)
                )
                .expect("writing to String cannot fail");
            }
        }
        for original in text {
            let covered = self
                .translations
                .iter()
                .filter_map(|(locale, catalog)| {
                    catalog.contains_key(original).then_some(locale.as_str())
                })
                .collect::<Vec<_>>()
                .join(",");
            writeln!(output, "T\t{}\t{covered}", hex(original))
                .expect("writing to String cannot fail");
        }
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graph_includes_all_conditional_routes_and_cycles_without_running_them() {
        let source = "# start later in the file\nscene start|harbor\nwhen flag|yes|conditional\nwhen-num count|eq|2|numeric\nchoice Open|chosen\nchoice Back|start\nscene conditional|room\ngo numeric\nscene numeric|dock\nend\nscene chosen|room\ngo start\nscene disconnected|dock\ngo floating\nscene floating|dock\ngo disconnected\n";
        let report = Story::parse(source).unwrap().authoring_wire();
        assert!(report.contains("S\tstart\tharbor\t2\t1\t0\n"));
        assert!(report.contains("S\tnumeric\tdock\t9\t1\t1\n"));
        assert!(report.contains("S\tconditional\troom\t7\t1\t0\n"));
        assert!(report.contains("S\tdisconnected\tdock\t13\t0\t0\n"));
        assert!(report.contains("S\tfloating\tdock\t15\t0\t0\n"));
        assert!(report.contains("E\tstart\tconditional\tconditional\t666c6167203d20796573\n"));
        assert!(report.contains("E\tstart\tnumeric\tconditional\t636f756e742045712032\n"));
        assert!(report.contains("E\tstart\tchosen\tchoice\t4f70656e\n"));
        assert!(report.contains("E\tchosen\tstart\tjump\t436f6e74696e7565\n"));
    }

    #[test]
    fn extraction_covers_display_text_and_deduplicates_keys() {
        let source = "translate es|Hello|Hola\ntranslate fr|Hello|Bonjour\ntranslate es|Unknown key|Unused\nscene start|harbor\nsay A|Hello\nsay A|こんにちは\nvideo tide|chart|Caption|once\nui column\nwidget label|heading|Heading\nwidget-if flag|yes|label|extra|Extra\nwidget choice|advance|1|Open\nscreen Menu|Prompt\nchoice Open|finish\nscene finish|harbor\nend";
        let report = Story::parse(source).unwrap().authoring_wire();
        for text in [
            "A",
            "こんにちは",
            "Caption",
            "Heading",
            "Extra",
            "Open",
            "Menu",
            "Prompt",
        ] {
            assert!(report.contains(&format!("T\t{}\t\n", hex(text))));
        }
        assert_eq!(report.matches("T\t4f70656e\t").count(), 1);
        assert!(report.contains("L\tes\nL\tfr\n"));
        assert!(report.contains("T\t48656c6c6f\tes,fr\n"));
        assert!(!report.contains(&format!("T\t{}\t", hex("Unknown key"))));
        assert_eq!(hex("tab\tline"), "746162096c696e65");
    }

    #[test]
    fn new_authoring_features_have_call_edges_and_exact_translation_keys() {
        let source = "ui-template a|column\ntemplate-widget a|image|pic|art|Art\ntemplate-widget a|label-format|hud|Day ${day}\nscene start|room\nsay-format A|Day ${day}\nsay-rich A|Hello [em]friend[/em]\ncall sub\nui-use a\nwidget advance|next|Continue\nwidget label-format|date|Current ${day}\nsay A|Hi\nend\nscene sub|porch\nreturn";
        let story = Story::parse(source).unwrap();
        let report = story.authoring_wire();
        assert!(report.contains("E\tstart\tsub\tcall\t"));
        assert!(report.contains(&format!("T\t{}\t", hex("Hello friend"))));
        assert!(report.contains(&format!("T\t{}\t", hex("Art"))));
        assert!(!report.contains(&hex("Day ${day}")));
        assert!(!report.contains(&hex("Current ${day}")));
        assert_eq!(
            story.ui_templates["a"].image_assets().collect::<Vec<_>>(),
            vec!["art"]
        );
        assert!(story.author_asset_wire().contains("background\tart\t\n"));
    }

    #[cfg(feature = "scripting")]
    #[test]
    fn ignores_script_body_and_preserves_actual_source_lines() {
        let source = "scene start|room\nscript-begin\n// scene hidden|fake\nvars.score = 1;\nscript-end\ngo next\nscene next|room\nend";
        let report = Story::parse(source).unwrap().authoring_wire();
        assert!(report.contains("S\tnext\troom\t7\t1\t1"));
        assert!(!report.contains("hidden"));
    }
}

#[cfg(test)]
mod ide_tests {
    use super::*;
    use crate::{Action, Engine};

    #[test]
    fn exact_preview_lines_across_jump_choice_and_rollback() {
        let story = Story::parse("# Origin\nscene start|room\nset n|yes\nsay A|First\nchoice Go|end\nchoice Other|end\nscene end|hall\nshow A|smile|left\nsay A|Last\nend").unwrap();
        let mut engine = Engine::new(story).unwrap();
        assert_eq!(engine.interaction_source_lines(), (2, 4));
        engine.apply(Action::Advance).unwrap();
        assert_eq!(engine.interaction_source_lines(), (2, 5));
        engine.apply(Action::Choose(1)).unwrap();
        assert_eq!(engine.interaction_source_lines(), (7, 9));
        engine.apply(Action::Advance).unwrap();
        assert_eq!(engine.interaction_source_lines(), (7, 10));
        engine.rollback().unwrap();
        assert_eq!(engine.interaction_source_lines(), (7, 9));
    }

    #[test]
    fn asset_references_include_rigs_conditional_widgets_and_unreachable_scenes() {
        let story = Story::parse("rig doll|1|1\nrig-layer doll|body|A|base|0|0|200|200\nscene start|room\nshow A|smile|left\nplay music|theme\nplay voice|greeting\nvideo clip|poster|Caption|once\nui column\nwidget image|picture|map|Map\nwidget-if n|yes|image|extra|portrait|Portrait\nwidget label|caption|Text\nsay A|Hi\nend\nscene orphan|hall\nplay sound|chime\nend").unwrap();
        assert_eq!(
            story.author_asset_wire(),
            "audio\tchime\t\naudio\tgreeting\t\naudio\ttheme\t\nbackground\thall\t\nbackground\tmap\t\nbackground\tportrait\t\nbackground\tposter\t\nbackground\troom\t\nsprite\tA\tbase\nsprite\tA\tsmile\nvideo\tclip\t\n"
        );
    }

    #[cfg(feature = "scripting")]
    #[test]
    fn preview_lines_skip_multiline_script_body() {
        let source = "scene start|room\nscript-begin\nvars.n = 1;\nscript-end\nsay A|Hi\nend";
        let engine = Engine::new(Story::parse(source).unwrap()).unwrap();
        assert_eq!(engine.interaction_source_lines(), (1, 5));
    }
}
