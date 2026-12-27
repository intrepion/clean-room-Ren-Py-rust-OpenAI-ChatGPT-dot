use std::{collections::BTreeSet, path::Path};
use storyloom_core::{Action, Engine, Story, View};

const SOURCE: &str = concat!(
    include_str!("../../../examples/a-seat-in-the-dark/01-arrival.loom"),
    "\n",
    include_str!("../../../examples/a-seat-in-the-dark/02-mae.loom"),
    "\n",
    include_str!("../../../examples/a-seat-in-the-dark/03-kiran.loom"),
    "\n",
    include_str!("../../../examples/a-seat-in-the-dark/04-ruth.loom")
);

const ENDINGS: [[&str; 2]; 3] = [
    ["last_reel", "two_copies"],
    ["one_more_sunday", "things_we_remember"],
    ["at_the_door", "breakfast"],
];
const EXTRAS: [&str; 3] = ["spare_chair", "same_table", "first_day"];

fn drawable(engine: &Engine) {
    let media =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/a-seat-in-the-dark/media");
    assert!(media.join(format!("{}.png", engine.background())).is_file());
    for (_, sprite) in engine.sprites() {
        assert!(
            media
                .join(format!("{}-{}.png", sprite.character, sprite.pose))
                .is_file(),
            "missing art for {} {}",
            sprite.character,
            sprite.pose
        );
    }
}

fn choose(engine: &mut Engine, story: &Story, idx: usize, count: usize) {
    assert!(matches!(engine.view(), View::Choices(choices) if choices.len() == count));
    let before = engine.save();
    engine.apply(Action::Choose(idx)).unwrap();
    let state = engine.save();
    let restored = Engine::load(story.clone(), &state).unwrap();
    assert_eq!(restored.view(), engine.view());
    assert_eq!(restored.save(), state);
    let mut rolled = engine.clone();
    rolled.rollback().unwrap();
    assert_eq!(rolled.save(), before);
}

fn advance(
    engine: &mut Engine,
    story: &Story,
    words: &mut usize,
    interactions: &mut usize,
    unlocked: &mut BTreeSet<String>,
) {
    loop {
        assert!(*interactions < 180, "unexpected loop");
        drawable(engine);
        for (key, value) in engine.variables() {
            if let Some(id) = key.strip_prefix("unlock_")
                && value == "yes"
                && unlocked.insert(id.to_string())
            {
                assert!(matches!(engine.view(), View::Dialogue { .. }));
                let checkpoint = engine.save();
                let replay = Engine::load(story.clone(), &checkpoint).unwrap();
                assert_eq!(replay.view(), engine.view());
                assert_eq!(replay.background(), engine.background());
                assert_eq!(replay.variable(key), Some("yes"));
                assert_eq!(replay.save(), checkpoint);
            }
        }
        match engine.view() {
            View::Dialogue { text, .. } => {
                *words += text.split_whitespace().count();
                *interactions += 1;
                engine.apply(Action::Advance).unwrap();
            }
            View::Choices(_) | View::End => return,
        }
    }
}

#[test]
fn every_route_has_distinct_endings_and_relationship_scenes_with_exact_replay() {
    let story = Story::parse(SOURCE).unwrap();
    let mut endings = BTreeSet::new();
    let mut gallery = BTreeSet::new();
    let mut stats = Vec::new();
    for (route, route_endings) in ENDINGS.iter().enumerate() {
        for relationship in 0..2 {
            for (decision, ending) in route_endings.iter().enumerate() {
                let mut engine = Engine::new(story.clone()).unwrap();
                let mut words = 0;
                let mut interactions = 4; // Four choices on every route.
                let mut unlocked = BTreeSet::new();
                choose(&mut engine, &story, 0, 1);
                advance(
                    &mut engine,
                    &story,
                    &mut words,
                    &mut interactions,
                    &mut unlocked,
                );
                choose(&mut engine, &story, route, 3);
                advance(
                    &mut engine,
                    &story,
                    &mut words,
                    &mut interactions,
                    &mut unlocked,
                );
                choose(&mut engine, &story, relationship, 2);
                advance(
                    &mut engine,
                    &story,
                    &mut words,
                    &mut interactions,
                    &mut unlocked,
                );
                choose(&mut engine, &story, decision, 2);
                advance(
                    &mut engine,
                    &story,
                    &mut words,
                    &mut interactions,
                    &mut unlocked,
                );
                assert_eq!(engine.view(), View::End);
                assert_eq!(engine.variable("ending"), Some(*ending));
                let mut expected = BTreeSet::from([ending.to_string()]);
                if relationship == 0 {
                    expected.insert(EXTRAS[route].to_string());
                }
                assert_eq!(unlocked, expected);
                endings.insert(*ending);
                gallery.extend(unlocked);
                stats.push((words, interactions));
                let finished = engine.save();
                let restored = Engine::load(story.clone(), &finished).unwrap();
                assert_eq!(restored.save(), finished);
                assert_eq!(restored.variable("ending"), Some(*ending));
                engine.restart().unwrap();
                assert_eq!(engine.variable("ending"), Some("unresolved"));
                assert!(engine.variables().all(|(k, _)| !k.starts_with("unlock_")));
            }
        }
    }
    assert_eq!(endings.len(), 6);
    assert_eq!(gallery.len(), 9);
    assert_eq!(stats.len(), 12);
    let min_words = stats.iter().map(|s| s.0).min().unwrap();
    let max_words = stats.iter().map(|s| s.0).max().unwrap();
    let min_interactions = stats.iter().map(|s| s.1).min().unwrap();
    let max_interactions = stats.iter().map(|s| s.1).max().unwrap();
    assert!(min_words >= 1000 && max_words <= 4000);
    println!(
        "{} paths; {}–{} dialogue words; {}–{} interactions; {} gallery unlocks",
        stats.len(),
        min_words,
        max_words,
        min_interactions,
        max_interactions,
        gallery.len()
    );
}
