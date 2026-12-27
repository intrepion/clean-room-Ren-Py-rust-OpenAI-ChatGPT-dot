#![cfg(feature = "scripting")]
use std::{collections::BTreeSet, path::Path};
use storyloom_core::{Action, Engine, Story, View};

const SOURCE: &str = concat!(
    include_str!("../../../examples/the-quiet-floor/01-arrival.loom"),
    "\n",
    include_str!("../../../examples/the-quiet-floor/02-register.loom"),
    "\n",
    include_str!("../../../examples/the-quiet-floor/03-exchange.loom"),
    "\n",
    include_str!("../../../examples/the-quiet-floor/04-service.loom"),
    "\n",
    include_str!("../../../examples/the-quiet-floor/05-between-nights.loom"),
    "\n",
    include_str!("../../../examples/the-quiet-floor/06-second-register.loom"),
    "\n",
    include_str!("../../../examples/the-quiet-floor/07-second-exchange.loom"),
    "\n",
    include_str!("../../../examples/the-quiet-floor/08-second-service.loom"),
    "\n",
    include_str!("../../../examples/the-quiet-floor/09-last-night.loom"),
    "\n",
    include_str!("../../../examples/the-quiet-floor/10-threshold.loom"),
    "\n",
    include_str!("../../../examples/the-quiet-floor/11-endings.loom"),
);

const PEOPLE: [&str; 3] = ["iris", "jonah", "rhea"];

#[derive(Clone, Default)]
struct Passage {
    words: usize,
    interactions: usize,
    unlocks: BTreeSet<String>,
}

#[derive(Default)]
struct Stats {
    paths: usize,
    endings: BTreeSet<String>,
    gallery: BTreeSet<String>,
    schedules: BTreeSet<String>,
    proof_scores: BTreeSet<i64>,
    final_scores: BTreeSet<i64>,
    controls: BTreeSet<String>,
    modes: BTreeSet<String>,
    music: BTreeSet<String>,
    sound: BTreeSet<String>,
    voice: BTreeSet<String>,
    words: Vec<usize>,
    interactions: Vec<usize>,
}

fn assets(engine: &Engine, stats: &mut Stats) {
    let media = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/the-quiet-floor/media");
    assert!(media.join(format!("{}.png", engine.background())).is_file());
    for (_, sprite) in engine.sprites() {
        assert!(
            media
                .join(format!("{}-{}.png", sprite.character, sprite.pose))
                .is_file()
        );
    }
    let audio = engine.audio();
    for (cue, seen) in [
        (&audio.music, &mut stats.music),
        (&audio.sound, &mut stats.sound),
        (&audio.voice, &mut stats.voice),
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

fn walk(engine: &mut Engine, story: &Story, p: &mut Passage, stats: &mut Stats) {
    for _ in 0..140 {
        assets(engine, stats);
        for (key, value) in engine.variables() {
            if let Some(id) = key.strip_prefix("unlock_")
                && value == "yes"
                && p.unlocks.insert(id.into())
            {
                assert!(matches!(engine.view(), View::Dialogue { .. }));
                if stats.gallery.insert(id.into()) {
                    let save = engine.save();
                    let restored = Engine::load(story.clone(), &save).unwrap();
                    assert_eq!(restored.view(), engine.view());
                    assert_eq!(restored.audio(), engine.audio());
                    assert_eq!(
                        restored.variables().collect::<Vec<_>>(),
                        engine.variables().collect::<Vec<_>>()
                    );
                    assert_eq!(restored.save(), save);
                }
            }
        }
        match engine.view() {
            View::Dialogue { text, .. } => {
                p.words += text.split_whitespace().count();
                p.interactions += 1;
                engine.apply(Action::Advance).unwrap();
            }
            View::Choices(_) | View::End => return,
        }
    }
    panic!("next interaction not reached; potential story loop");
}

fn select(
    engine: &mut Engine,
    story: &Story,
    p: &mut Passage,
    stats: &mut Stats,
    index: usize,
    verify: bool,
) {
    let View::Choices(choices) = engine.view() else {
        panic!("expected choice, got {:?}", engine.view());
    };
    assert!(index < choices.len());
    let previous = engine.save();
    p.interactions += 1;
    engine.apply(Action::Choose(index)).unwrap();
    if verify {
        let save = engine.save();
        let restored = Engine::load(story.clone(), &save).unwrap();
        assert_eq!(restored.view(), engine.view());
        assert_eq!(restored.ui_wire(), engine.ui_wire());
        assert_eq!(
            restored.ui_interactions_wire(),
            engine.ui_interactions_wire()
        );
        assert_eq!(restored.save(), save);
        let mut rolled = engine.clone();
        rolled.rollback().unwrap();
        assert_eq!(rolled.save(), previous);
    }
    walk(engine, story, p, stats);
}

fn puzzle(
    engine: &mut Engine,
    story: &Story,
    p: &mut Passage,
    stats: &mut Stats,
    correct: bool,
    wrong_last: bool,
    verify: bool,
) {
    let View::Choices(choices) = engine.view() else {
        panic!("expected puzzle")
    };
    let index = if correct {
        0
    } else if wrong_last {
        choices.len() - 1
    } else {
        1
    };
    select(engine, story, p, stats, index, verify);
}

fn number(engine: &Engine, name: &str) -> i64 {
    engine.variable(name).unwrap().parse().unwrap()
}

fn ending_for(
    plan: usize,
    copy: bool,
    breadth: i64,
    proof: i64,
    final_score: i64,
    trusted: bool,
) -> &'static str {
    match plan {
        0 => "dawn",
        1 if copy && breadth >= 2 && proof >= 3 && final_score >= 2 => "witness",
        1 => "unverified",
        2 if trusted && final_score == 3 => "closed",
        2 => "echo",
        3 if !copy && trusted && proof >= 3 && final_score == 3 => "hidden",
        3 => "guest",
        _ => unreachable!(),
    }
}

#[test]
fn interlocking_night_schedule_evidence_and_endings() {
    let story = Story::parse(SOURCE).unwrap();
    let mut stats = Stats::default();
    // Equivalence-class matrix: every schedule pair, both supply options,
    // both relationship policies, all proof counts, 3 companions, all final
    // scores and all 4 plans. Alternate wrong labels share destinations; the
    // proof pattern exercises both first and last incorrect targets.
    for (first, first_name) in PEOPLE.iter().enumerate() {
        for (second, second_name) in PEOPLE.iter().enumerate() {
            for proof_count in 0..=4 {
                for trust in [false, true] {
                    for copy in [false, true] {
                        let mut engine = Engine::new(story.clone()).unwrap();
                        let mut p = Passage::default();
                        walk(&mut engine, &story, &mut p, &mut stats);
                        select(&mut engine, &story, &mut p, &mut stats, 0, false);
                        select(&mut engine, &story, &mut p, &mut stats, first, true);
                        for task in 0..2 {
                            puzzle(
                                &mut engine,
                                &story,
                                &mut p,
                                &mut stats,
                                task < proof_count,
                                task % 2 == 1,
                                false,
                            );
                        }
                        select(
                            &mut engine,
                            &story,
                            &mut p,
                            &mut stats,
                            if trust { 0 } else { 1 },
                            false,
                        );
                        select(
                            &mut engine,
                            &story,
                            &mut p,
                            &mut stats,
                            if copy { 0 } else { 1 },
                            false,
                        );
                        select(&mut engine, &story, &mut p, &mut stats, second, true);
                        for task in 2..4 {
                            puzzle(
                                &mut engine,
                                &story,
                                &mut p,
                                &mut stats,
                                task < proof_count,
                                task % 2 == 1,
                                false,
                            );
                        }
                        select(
                            &mut engine,
                            &story,
                            &mut p,
                            &mut stats,
                            if trust { 0 } else { 1 },
                            false,
                        );
                        assert_eq!(engine.variable("first"), Some(*first_name));
                        assert_eq!(engine.variable("second"), Some(*second_name));
                        assert_eq!(number(&engine, "proof"), proof_count);
                        let breadth = if first == second { 1 } else { 2 };
                        assert_eq!(number(&engine, "breadth"), breadth);
                        assert_eq!(number(&engine, "night"), 3);
                        let expected_memory = if first == second && trust {
                            Some(format!("{first_name}_memory"))
                        } else {
                            None
                        };
                        assert_eq!(
                            p.unlocks,
                            expected_memory.into_iter().collect::<BTreeSet<_>>()
                        );
                        for (companion, who) in PEOPLE.iter().enumerate() {
                            let mut e = engine.clone();
                            let mut part = p.clone();
                            select(&mut e, &story, &mut part, &mut stats, companion, true);
                            assert_eq!(e.variable("companion"), Some(*who));
                            let trusted = number(&e, who) >= 2;
                            assert_eq!(number(&e, "trusted"), i64::from(trusted));
                            for final_score in 0..=3 {
                                let mut result = e.clone();
                                let mut ending_part = part.clone();
                                for task in 0..3 {
                                    puzzle(
                                        &mut result,
                                        &story,
                                        &mut ending_part,
                                        &mut stats,
                                        task < final_score,
                                        task % 2 == 1,
                                        false,
                                    );
                                }
                                assert_eq!(number(&result, "final_score"), final_score);
                                for plan in 0..4 {
                                    let mut final_engine = result.clone();
                                    let mut final_part = ending_part.clone();
                                    select(
                                        &mut final_engine,
                                        &story,
                                        &mut final_part,
                                        &mut stats,
                                        plan,
                                        false,
                                    );
                                    assert_eq!(final_engine.view(), View::End);
                                    let expected = ending_for(
                                        plan,
                                        copy,
                                        breadth,
                                        proof_count,
                                        final_score,
                                        trusted,
                                    );
                                    assert_eq!(final_engine.variable("ending"), Some(expected));
                                    let mut unlocked = p.unlocks.clone();
                                    unlocked.insert(expected.into());
                                    assert_eq!(final_part.unlocks, unlocked);
                                    if stats.endings.insert(expected.into()) {
                                        let saved = final_engine.save();
                                        let restored = Engine::load(story.clone(), &saved).unwrap();
                                        assert_eq!(restored.view(), View::End);
                                        assert_eq!(restored.save(), saved);
                                        assert_eq!(restored.variable("ending"), Some(expected));
                                        final_engine.restart().unwrap();
                                        assert_eq!(number(&final_engine, "night"), 1);
                                        assert_eq!(number(&final_engine, "proof"), 0);
                                        assert!(
                                            final_engine
                                                .variables()
                                                .all(|(k, _)| !k.starts_with("unlock_"))
                                        );
                                    }
                                    stats.paths += 1;
                                    stats
                                        .schedules
                                        .insert(format!("{first_name}:{second_name}"));
                                    stats.proof_scores.insert(proof_count);
                                    stats.final_scores.insert(final_score);
                                    stats.words.push(final_part.words);
                                    stats.interactions.push(final_part.interactions);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(stats.paths, 9 * 5 * 2 * 2 * 3 * 4 * 4);
    assert_eq!(stats.schedules.len(), 9);
    assert_eq!(
        stats.endings,
        BTreeSet::from(
            [
                "dawn",
                "witness",
                "unverified",
                "closed",
                "echo",
                "hidden",
                "guest"
            ]
            .map(String::from)
        )
    );
    assert_eq!(stats.gallery.len(), 10);
    assert_eq!(stats.proof_scores, BTreeSet::from([0, 1, 2, 3, 4]));
    assert_eq!(stats.final_scores, BTreeSet::from([0, 1, 2, 3]));
    assert_eq!(
        stats.controls,
        BTreeSet::from(["entry", "match", "hotspot"].map(String::from))
    );
    assert_eq!(
        stats.modes,
        BTreeSet::from(["novel", "bubble", "standard"].map(String::from))
    );
    assert_eq!(
        stats.music,
        BTreeSet::from(["arrival", "quiet", "unease", "threshold", "dawn"].map(String::from))
    );
    assert_eq!(
        stats.sound,
        BTreeSet::from(["ring", "click", "latch", "paper", "kettle", "whisper"].map(String::from))
    );
    assert_eq!(
        stats.voice,
        BTreeSet::from(["low", "breath"].map(String::from))
    );
    let min_words = *stats.words.iter().min().unwrap();
    let max_words = *stats.words.iter().max().unwrap();
    assert!(min_words >= 3500 && max_words <= 7000);
    println!(
        "{} tested routes; {}–{} dialogue words; {}–{} interactions; {} endings and {} gallery memories",
        stats.paths,
        min_words,
        max_words,
        stats.interactions.iter().min().unwrap(),
        stats.interactions.iter().max().unwrap(),
        stats.endings.len(),
        stats.gallery.len()
    );
}
