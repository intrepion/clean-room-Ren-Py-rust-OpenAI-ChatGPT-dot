use std::collections::BTreeSet;
use storyloom_core::{Action, Engine, Story, View};

const SOURCE: &str = concat!(
    include_str!("../../../examples/winter-signal/01-arrival.loom"),
    "\n",
    include_str!("../../../examples/winter-signal/02-archive.loom"),
    "\n",
    include_str!("../../../examples/winter-signal/03-signal.loom"),
    "\n",
    include_str!("../../../examples/winter-signal/04-midnight.loom"),
    "\n",
    include_str!("../../../examples/winter-signal/05-es-MX.loom")
);

#[derive(Default)]
struct Results {
    endings: BTreeSet<String>,
    patterns: BTreeSet<String>,
    paths: usize,
    min_words: usize,
    max_words: usize,
    min_interactions: usize,
    max_interactions: usize,
}

fn traverse(
    mut engine: Engine,
    story: &Story,
    mut words: usize,
    mut interactions: usize,
    stats: &mut Results,
) {
    loop {
        assert!(interactions < 240, "unexpected loop");
        match engine.view() {
            View::Dialogue { text, .. } => {
                words += text.split_whitespace().count();
                interactions += 1;
                engine.apply(Action::Advance).unwrap();
            }
            View::Choices(choices) => {
                let count = choices.len();
                interactions += 1;
                let before = engine.save();
                for idx in 0..count {
                    let mut branch = engine.clone();
                    branch.apply(Action::Choose(idx)).unwrap();
                    assert!(branch.variable("pins").unwrap().parse::<i64>().unwrap() >= 0);
                    let state = branch.save();
                    let restored = Engine::load(story.clone(), &state).unwrap();
                    assert_eq!(restored.view(), branch.view());
                    assert_eq!(restored.save(), state);
                    let mut rolled = branch.clone();
                    rolled.rollback().unwrap();
                    assert_eq!(rolled.save(), before);
                    traverse(branch, story, words, interactions, stats);
                }
                return;
            }
            View::End => {
                let ending = engine.variable("ending").unwrap().to_owned();
                assert_ne!(ending, "unresolved");
                stats.endings.insert(ending);
                stats
                    .patterns
                    .insert(engine.variable("pattern").unwrap().into());
                stats.paths += 1;
                stats.min_words = if stats.min_words == 0 {
                    words
                } else {
                    stats.min_words.min(words)
                };
                stats.max_words = stats.max_words.max(words);
                stats.min_interactions = if stats.min_interactions == 0 {
                    interactions
                } else {
                    stats.min_interactions.min(interactions)
                };
                stats.max_interactions = stats.max_interactions.max(interactions);
                return;
            }
        }
    }
}

#[test]
fn all_playthroughs_reach_an_ending_and_replay() {
    let story = Story::parse(SOURCE).unwrap();
    let mut engine = Engine::new(story.clone()).unwrap();
    // The About menu intentionally loops back to the title instead of ending.
    let start = engine.save();
    engine.apply(Action::Choose(1)).unwrap();
    engine.apply(Action::Advance).unwrap();
    engine.apply(Action::Advance).unwrap();
    assert!(matches!(engine.view(), View::Choices(_)));
    engine.restart().unwrap();
    assert_eq!(engine.save(), start);
    let english = engine.save();
    engine.set_locale("es-MX").unwrap();
    assert_eq!(engine.translated("Begin the journey"), "Comenzar el viaje");
    assert_eq!(engine.save(), english);
    engine.set_locale("default").unwrap();
    engine.apply(Action::Choose(0)).unwrap();
    let mut stats = Results::default();
    traverse(engine, &story, 0, 1, &mut stats);
    assert_eq!(
        stats.endings,
        BTreeSet::from(["library".into(), "review".into(), "workshop".into()])
    );
    assert_eq!(stats.paths, 384);
    assert_eq!(
        stats.patterns,
        BTreeSet::from(["1".into(), "2".into(), "3".into()])
    );
    assert!(
        stats.min_words >= 3300,
        "shortest route: {} words",
        stats.min_words
    );
    assert!(
        stats.max_words <= 6200,
        "longest route: {} words",
        stats.max_words
    );
    println!(
        "{} complete routes; {}–{} dialogue words; {}–{} interactions",
        stats.paths,
        stats.min_words,
        stats.max_words,
        stats.min_interactions,
        stats.max_interactions
    );
}
