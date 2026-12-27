use std::{collections::BTreeSet, path::Path};
use storyloom_core::{Action, Engine, Story, View};

const SOURCE: &str = concat!(
    include_str!("../../../examples/a-place-at-the-table/01-arrival.loom"),
    "\n",
    include_str!("../../../examples/a-place-at-the-table/02-friday-amara.loom"),
    "\n",
    include_str!("../../../examples/a-place-at-the-table/03-friday-teo.loom"),
    "\n",
    include_str!("../../../examples/a-place-at-the-table/04-friday-lin.loom"),
    "\n",
    include_str!("../../../examples/a-place-at-the-table/05-saturday.loom"),
    "\n",
    include_str!("../../../examples/a-place-at-the-table/06-saturday-amara.loom"),
    "\n",
    include_str!("../../../examples/a-place-at-the-table/07-saturday-teo.loom"),
    "\n",
    include_str!("../../../examples/a-place-at-the-table/08-saturday-lin.loom"),
    "\n",
    include_str!("../../../examples/a-place-at-the-table/09-sunday.loom"),
    "\n",
    include_str!("../../../examples/a-place-at-the-table/10-relationships.loom"),
);

#[derive(Default)]
struct Stats {
    paths: usize,
    endings: BTreeSet<String>,
    schedules: BTreeSet<String>,
    preparations: BTreeSet<(u32, String)>,
    words: Vec<usize>,
    interactions: Vec<usize>,
    music: BTreeSet<String>,
    sounds: BTreeSet<String>,
    voices: BTreeSet<String>,
    modes: BTreeSet<String>,
    controls: BTreeSet<String>,
}

fn check_media(engine: &Engine, stats: &mut Stats) {
    let media =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/a-place-at-the-table/media");
    assert!(media.join(format!("{}.png", engine.background())).is_file());
    for (_, sprite) in engine.sprites() {
        assert!(
            media
                .join(format!("{}-{}.png", sprite.character, sprite.pose))
                .is_file(),
            "missing sprite {} {}",
            sprite.character,
            sprite.pose
        );
    }
    let audio = engine.audio();
    for (cue, seen) in [
        (&audio.music, &mut stats.music),
        (&audio.sound, &mut stats.sounds),
        (&audio.voice, &mut stats.voices),
    ] {
        if let Some(id) = cue {
            assert!(media.join(format!("{id}.wav")).is_file());
            seen.insert(id.clone());
        }
    }
    stats
        .modes
        .insert(engine.dialogue_wire().lines().next().unwrap().into());
    for record in engine.ui_interactions_wire().lines() {
        stats
            .controls
            .insert(record.split('|').nth(1).unwrap().into());
    }
}

fn traverse(
    mut engine: Engine,
    story: &Story,
    mut words: usize,
    mut interactions: usize,
    mut checked_unlock: bool,
    stats: &mut Stats,
) {
    loop {
        assert!(interactions < 300, "unexpected loop");
        check_media(&engine, stats);
        if !checked_unlock
            && engine
                .variables()
                .any(|(k, v)| k.starts_with("unlock_") && v == "yes")
        {
            // Gallery checkpoint must open at this scene's first dialogue,
            // with exact story, audio, posture, and variables restored.
            assert!(matches!(engine.view(), View::Dialogue { .. }));
            let checkpoint = engine.save();
            let restored = Engine::load(story.clone(), &checkpoint).unwrap();
            assert_eq!(restored.save(), checkpoint);
            assert_eq!(restored.view(), engine.view());
            assert_eq!(restored.background(), engine.background());
            assert_eq!(restored.audio(), engine.audio());
            assert_eq!(
                restored.variables().collect::<Vec<_>>(),
                engine.variables().collect::<Vec<_>>()
            );
            checked_unlock = true;
        }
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
                for index in 0..count {
                    let mut branch = engine.clone();
                    branch.apply(Action::Choose(index)).unwrap();
                    let checkpoint = branch.save();
                    let restored = Engine::load(story.clone(), &checkpoint).unwrap();
                    assert_eq!(restored.view(), branch.view());
                    assert_eq!(restored.ui_wire(), branch.ui_wire());
                    assert_eq!(
                        restored.ui_interactions_wire(),
                        branch.ui_interactions_wire()
                    );
                    assert_eq!(restored.save(), checkpoint);
                    let mut rolled = branch.clone();
                    rolled.rollback().unwrap();
                    assert_eq!(rolled.save(), before);
                    traverse(branch, story, words, interactions, checked_unlock, stats);
                }
                return;
            }
            View::End => {
                assert!(checked_unlock);
                let ending = engine.variable("ending").unwrap();
                let first = engine.variable("first_shift").unwrap();
                let second = engine.variable("second_shift").unwrap();
                let prep = engine.variable("prep").unwrap().parse::<u32>().unwrap();
                assert!(prep <= 4);
                assert_eq!(engine.variable("day"), Some("3"));
                if let Some(who) = ending.strip_suffix("_date") {
                    // A romantic invitation only becomes available after
                    // two chosen shifts together plus accepting extra time.
                    assert_eq!(first, who);
                    assert_eq!(second, who);
                    assert_eq!(engine.variable(who), Some("3"));
                }
                let unlocks = engine
                    .variables()
                    .filter(|(k, v)| k.starts_with("unlock_") && *v == "yes")
                    .collect::<Vec<_>>();
                assert_eq!(unlocks, vec![(format!("unlock_{ending}").as_str(), "yes")]);
                assert_eq!(
                    engine.variable("prep_result"),
                    Some(if prep >= 3 { "ready" } else { "helped" })
                );
                stats.paths += 1;
                stats.endings.insert(ending.into());
                stats.schedules.insert(format!("{first}:{second}"));
                stats
                    .preparations
                    .insert((prep, engine.variable("prep_result").unwrap().into()));
                stats.words.push(words);
                stats.interactions.push(interactions);
                let complete = engine.save();
                let restored = Engine::load(story.clone(), &complete).unwrap();
                assert_eq!(restored.view(), View::End);
                assert_eq!(restored.save(), complete);
                engine.restart().unwrap();
                assert_eq!(engine.variable("ending"), Some("unresolved"));
                assert_eq!(engine.variable("day"), Some("1"));
                for who in ["amara", "teo", "lin"] {
                    assert_eq!(engine.variable(who), Some("0"));
                }
                assert!(engine.variables().all(|(k, _)| !k.starts_with("unlock_")));
                return;
            }
        }
    }
}

#[test]
fn all_schedule_minigame_and_relationship_paths_replay_exactly() {
    let story = Story::parse(SOURCE).unwrap();
    let mut stats = Stats::default();
    traverse(
        Engine::new(story.clone()).unwrap(),
        &story,
        0,
        0,
        false,
        &mut stats,
    );
    assert_eq!(stats.paths, 1200);
    assert_eq!(stats.schedules.len(), 9);
    assert_eq!(
        stats.endings,
        BTreeSet::from(
            [
                "amara_date",
                "amara_friend",
                "teo_date",
                "teo_friend",
                "lin_date",
                "lin_friend",
                "own_time"
            ]
            .map(String::from)
        )
    );
    assert_eq!(
        stats.preparations,
        BTreeSet::from([
            (0, "helped".into()),
            (1, "helped".into()),
            (2, "helped".into()),
            (3, "ready".into()),
            (4, "ready".into())
        ])
    );
    assert_eq!(
        stats.music,
        BTreeSet::from(["morning", "quiet", "busy", "evening"].map(String::from))
    );
    assert_eq!(
        stats.sounds,
        BTreeSet::from(["knock", "chime", "kettle", "paper"].map(String::from))
    );
    assert_eq!(
        stats.voices,
        BTreeSet::from(["pleased", "thoughtful"].map(String::from))
    );
    assert_eq!(
        stats.modes,
        BTreeSet::from(["novel", "bubble", "standard"].map(String::from))
    );
    assert_eq!(
        stats.controls,
        BTreeSet::from(["entry", "match", "hotspot"].map(String::from))
    );
    let min_words = *stats.words.iter().min().unwrap();
    let max_words = *stats.words.iter().max().unwrap();
    assert!(min_words >= 3000 && max_words <= 5500);
    println!(
        "{} paths; {}–{} dialogue words; {}–{} interactions; {} schedule pairs; {} endings",
        stats.paths,
        min_words,
        max_words,
        stats.interactions.iter().min().unwrap(),
        stats.interactions.iter().max().unwrap(),
        stats.schedules.len(),
        stats.endings.len()
    );
}
