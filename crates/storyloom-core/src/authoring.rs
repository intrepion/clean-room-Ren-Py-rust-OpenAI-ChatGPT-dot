//! Read-only structural analysis. This deliberately does not simulate conditions.
use super::{Command, Story};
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
                    Command::Say(speaker, line) | Command::Screen(speaker, line) => {
                        text.extend([speaker.as_str(), line.as_str()]);
                    }
                    Command::Widget(widget) | Command::WidgetIf(_, _, widget) => {
                        text.insert(widget.text.as_str());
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

    #[cfg(feature = "scripting")]
    #[test]
    fn ignores_script_body_and_preserves_actual_source_lines() {
        let source = "scene start|room\nscript-begin\n// scene hidden|fake\nvars.score = 1;\nscript-end\ngo next\nscene next|room\nend";
        let report = Story::parse(source).unwrap().authoring_wire();
        assert!(report.contains("S\tnext\troom\t7\t1\t1"));
        assert!(!report.contains("hidden"));
    }
}
