use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};
use storyloom_core::View;
use storyloom_desktop::{Canvas, Command, Host, Layout};
const SOURCE: &str = "scene start|harbor\nsay Mira|Hello.\nchoice Go|tower\nchoice Stay|harbor\nscene tower|tower\nsay A|Tower.\nend\nscene harbor|harbor\nend";
static COUNTER: AtomicU64 = AtomicU64::new(0);
fn path() -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "storyloom-test-{}-{}.save",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ))
}
#[test]
fn keyboard_mouse_layout_and_save() {
    let save = path();
    let mut host = Host::new(SOURCE).unwrap();
    let layout = Layout::for_view(host.engine().view());
    assert_eq!(layout.buttons.len(), 5);
    assert!(matches!(host.engine().view(), View::Dialogue { .. }));
    host.dispatch(Command::Advance, &save).unwrap();
    let layout = Layout::for_view(host.engine().view());
    assert_eq!(layout.buttons.len(), 6);
    let option = layout
        .buttons
        .iter()
        .find(|b| b.command == Command::Choose(1))
        .unwrap();
    let canvas = Canvas::new(1920, 1080).unwrap();
    let physical = canvas.to_physical(option.rect.x + 2.0, option.rect.y + 2.0);
    let virtual_point = canvas.to_logical(physical.0, physical.1).unwrap();
    assert_eq!(
        layout.hit(virtual_point.0, virtual_point.1),
        Some(Command::Choose(1))
    );
    host.dispatch(Command::Save, &save).unwrap();
    let saved = fs::read_to_string(&save).unwrap();
    assert!(host.dispatch(Command::Choose(2), &save).is_err());
    assert_eq!(host.engine().save(), saved);
    host.dispatch(Command::Choose(1), &save).unwrap();
    assert_eq!(host.engine().view(), View::End);
    host.dispatch(Command::Load, &save).unwrap();
    assert!(matches!(host.engine().view(), View::Choices(_)));
    host.dispatch(Command::Back, &save).unwrap();
    assert!(matches!(host.engine().view(), View::Dialogue { .. }));
    fs::write(&save, "invalid").unwrap();
    let old = host.engine().save();
    assert!(host.dispatch(Command::Load, &save).is_err());
    assert_eq!(host.engine().save(), old);
    host.dispatch(Command::Restart, &save).unwrap();
    host.dispatch(Command::PageDown, &save).unwrap();
    assert_eq!(host.scroll(), 1);
    host.dispatch(Command::PageUp, &save).unwrap();
    assert_eq!(host.scroll(), 0);
    host.dispatch(Command::Save, &save).unwrap();
    assert_eq!(fs::read_to_string(&save).unwrap(), old);
    fs::remove_file(save).unwrap();
}
#[test]
fn letterboxing_and_all_choice_buttons() {
    assert!(Canvas::new(0, 500).is_none());
    assert!(Canvas::new(500, 0).is_none());
    let c = Canvas::new(1200, 540).unwrap();
    assert!(c.to_logical(0., 0.).is_none());
    assert!(c.to_logical(1200., 540.).is_none());
    assert_eq!(c.to_logical(120., 0.), Some((0., 0.)));
    let mut s = "scene start|harbor\n".to_owned();
    for i in 0..16 {
        s.push_str(&format!("choice Choice {i}|end\n"));
    }
    s.push_str("scene end|harbor\nend");
    let host = Host::new(&s).unwrap();
    let layout = Layout::for_view(host.engine().view());
    for i in 0..16 {
        let b = layout
            .buttons
            .iter()
            .find(|b| b.command == Command::Choose(i))
            .unwrap();
        assert_eq!(
            layout.hit(b.rect.x + 1.0, b.rect.y + 1.0),
            Some(Command::Choose(i))
        );
    }
    assert_eq!(layout.hit(0., 0.), None);
    assert!(Host::new("bad").is_err());
}

#[test]
fn error_paths_preserve_state_and_existing_save() {
    assert!(Host::new("scene start|bg\ngo start").is_err());
    let save = path();
    let mut host = Host::new("scene start|room\nend").unwrap();
    let old = host.engine().save();
    assert_eq!(Layout::for_view(host.engine().view()).buttons.len(), 4);
    assert!(host.dispatch(Command::Advance, &save).is_err());
    assert!(host.dispatch(Command::Back, &save).is_err());
    assert!(host.dispatch(Command::Load, &save).is_err());
    assert!(host.dispatch(Command::Save, &save.join("missing")).is_err());
    fs::create_dir(&save).unwrap();
    assert!(host.dispatch(Command::Save, &save).is_err()); // atomic rename to a directory fails
    let mut temporary = save.as_os_str().to_os_string();
    temporary.push(format!(".{}.tmp", std::process::id()));
    assert!(!std::path::Path::new(&temporary).exists());
    fs::remove_dir(&save).unwrap();
    fs::write(&save, [0xff]).unwrap();
    assert!(host.dispatch(Command::Load, &save).is_err());
    fs::write(&save, "x".repeat(storyloom_core::MAX_SAVE + 1)).unwrap();
    assert!(host.dispatch(Command::Load, &save).is_err());
    assert_eq!(host.engine().save(), old);
    fs::remove_file(save).unwrap();
}

#[test]
fn portable_checkpoint_and_project_share_save_revision() {
    use storyloom_project::{Checkpoint, Project};
    let p = Project {
        gallery: Vec::new(),
        title: "Test".into(),
        source: SOURCE.into(),
        assets: Vec::new(),
    };
    let mut h = Host::from_project(p).unwrap();
    h.dispatch(Command::Advance, &path()).unwrap();
    let mut save = path();
    save.set_extension("json");
    h.dispatch(Command::Save, &save).unwrap();
    let cp = Checkpoint::parse(&fs::read_to_string(&save).unwrap()).unwrap();
    let restored = Host::from_checkpoint(cp.clone()).unwrap();
    assert_eq!(restored.engine().save(), h.engine().save());
    h.dispatch(Command::Choose(0), &save).unwrap();
    h.dispatch(Command::Load, &save).unwrap();
    assert_eq!(h.engine().save(), cp.save);
    let wrong = Checkpoint {
        title: None,
        gallery: Vec::new(),
        source: "scene start|room\nend".into(),
        ..cp.clone()
    };
    fs::write(&save, wrong.json()).unwrap();
    assert!(h.dispatch(Command::Load, &save).is_err());
    assert_eq!(h.engine().save(), cp.save);
    assert!(Host::from_checkpoint(wrong).is_err());
    fs::remove_file(save).unwrap();
}

#[test]
fn portable_invalid_revision_or_image_is_transactional() {
    use storyloom_project::{Checkpoint, Project};
    let save = path();
    let project=Project::parse(r#"{"format":"storyloom-project-v3","title":"Art","activeFile":"story.loom","files":[{"name":"story.loom","source":"scene start|harbor\nend"}],"assets":[{"kind":"background","id":"harbor","pose":"","data":"iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGNgZGL+DwABFAEG1rmmRQAAAABJRU5ErkJggg=="}]}"#).unwrap();
    let mut host = Host::from_project(project).unwrap();
    assert_eq!(host.assets().len(), 1);
    let original = host.checkpoint();
    fs::write(&save, "{bad json").unwrap();
    assert!(host.dispatch(Command::Load, &save).is_err());
    let mut no_art = original.clone();
    no_art.assets.clear();
    fs::write(&save, no_art.json()).unwrap();
    assert!(host.dispatch(Command::Load, &save).is_err());
    let mut wrong_save = original.clone();
    wrong_save.save = "SL1:0000000000000000:".into();
    fs::write(&save, wrong_save.json()).unwrap();
    assert!(host.dispatch(Command::Load, &save).is_err());
    assert_eq!(host.checkpoint(), original);
    assert!(
        Host::from_checkpoint(Checkpoint {
            title: None,
            gallery: Vec::new(),
            source: "bad".into(),
            save: original.save.clone(),
            assets: Vec::new()
        })
        .is_err()
    );
    fs::remove_file(save).unwrap();
}

#[test]
fn keyboard_focus_wraps_and_primary_chooses() {
    let save = path();
    let mut h = Host::new(SOURCE).unwrap();
    assert_eq!(h.selected_choice(), None);
    assert_eq!(h.primary(), Command::Advance);
    assert!(h.dispatch(Command::FocusNext, &save).is_err());
    assert!(!h.focus_choice(0));
    h.dispatch(h.primary(), &save).unwrap();
    assert_eq!(h.selected_choice(), Some(0));
    assert!(!h.focus_choice(0));
    assert!(!h.focus_choice(9));
    h.dispatch(Command::FocusPrevious, &save).unwrap();
    assert_eq!(h.primary(), Command::Choose(1));
    h.dispatch(Command::FocusNext, &save).unwrap();
    assert_eq!(h.primary(), Command::Choose(0));
    assert!(h.focus_choice(1));
    h.dispatch(h.primary(), &save).unwrap();
    assert_eq!(h.engine().view(), View::End);
    h.dispatch(Command::Back, &save).unwrap();
    assert_eq!(h.selected_choice(), Some(0));
}

#[test]
fn long_desktop_save_and_rollback() {
    let source = format!(
        "scene start|room\nsay A|first\nsay A|second\ngo start\n#{}",
        "x".repeat(160000)
    );
    let save = path();
    let mut host = Host::new(&source).unwrap();
    for _ in 0..4097 {
        host.dispatch(Command::Advance, &save).unwrap();
    }
    host.dispatch(Command::Save, &save).unwrap();
    let raw = fs::read_to_string(&save).unwrap();
    assert!(raw.starts_with("SL1:"));
    assert!(raw.len() > 1100);
    let mut reopened = Host::new(&source).unwrap();
    reopened.dispatch(Command::Load, &save).unwrap();
    assert_eq!(reopened.engine().save(), raw);
    assert_eq!(reopened.engine().view(), host.engine().view());
    reopened.dispatch(Command::Back, &save).unwrap();
    reopened.dispatch(Command::Advance, &save).unwrap();
    assert_eq!(reopened.engine().save(), raw);
    fs::remove_file(save).unwrap();
}

#[test]
fn desktop_language_changes_labels_not_hit_targets() {
    let save = path();
    let mut host = Host::new(
        "translate es|Play|Jugar\nscene start|room\nchoice Play|done\nscene done|room\nend",
    )
    .unwrap();
    let layout = Layout::for_engine(host.engine());
    let button = layout
        .buttons
        .iter()
        .find(|b| b.command == Command::Choose(0))
        .unwrap();
    let rect = button.rect;
    assert_eq!(button.label, "1. Play");
    assert_eq!(host.cycle_locale(), "es");
    let layout = Layout::for_engine(host.engine());
    let button = layout
        .buttons
        .iter()
        .find(|b| b.command == Command::Choose(0))
        .unwrap();
    assert_eq!(button.label, "1. Jugar");
    assert_eq!(button.rect, rect);
    assert_eq!(
        layout.hit(rect.x + 1., rect.y + 1.),
        Some(Command::Choose(0))
    );
    host.dispatch(Command::Save, &save).unwrap();
    host.dispatch(Command::Choose(0), &save).unwrap();
    let _ = Layout::for_engine(host.engine());
    host.dispatch(Command::Load, &save).unwrap();
    assert_eq!(host.engine().locale(), "es");
    host.dispatch(Command::Restart, &save).unwrap();
    assert_eq!(host.engine().locale(), "es");
    assert_eq!(host.cycle_locale(), "default");
    fs::remove_file(save).unwrap();
}

#[test]
fn authored_top_panel_moves_hit_targets_not_global_controls() {
    let h = Host::new("scene start|room\npanel top\nsay A|Top.\nend").unwrap();
    let classic = Layout::for_view(h.engine().view());
    let top = Layout::for_engine(h.engine());
    assert_eq!(top.panel.y, 16.);
    let a = top
        .buttons
        .iter()
        .find(|b| b.command == Command::Advance)
        .unwrap();
    assert_eq!(
        top.hit(a.rect.x + 1., a.rect.y + 1.),
        Some(Command::Advance)
    );
    assert_eq!(classic.buttons[0].rect, top.buttons[0].rect);
    let menu =
        Host::new("scene start|room\npanel top\nchoice Go|end\nscene end|room\nend").unwrap();
    let choices = Layout::for_engine(menu.engine());
    assert_eq!(choices.panel.y, 95.);
    let a = choices
        .buttons
        .iter()
        .find(|b| b.command == Command::Choose(0))
        .unwrap();
    assert_eq!(
        choices.hit(a.rect.x + 1., a.rect.y + 1.),
        Some(Command::Choose(0))
    );
}

#[test]
fn bundle_saves_reference_revision_and_restore_transactionally() {
    fn library(title: &str, source: &str) -> storyloom_project::MediaBundle {
        // Test sources contain only ASCII and newlines.
        let m = format!(
            r#"{{"format":"storyloom-media-v1","project":{{"format":"storyloom-project-v2","title":"{title}","activeFile":"s.loom","files":[{{"name":"s.loom","source":"{}"}}]}},"blobs":[],"assets":[]}}"#,
            source.replace('\n', "\\n")
        );
        let mut b = b"SLB1".to_vec();
        b.extend((m.len() as u32).to_be_bytes());
        b.extend(m.as_bytes());
        storyloom_project::MediaBundle::parse(&b).unwrap()
    }
    let source = "scene start|room\nsay A|hello\nsay B|world\nend";
    let save = path();
    let mut h = Host::from_bundle(library("first", source)).unwrap();
    h.dispatch(Command::Advance, &save).unwrap();
    let expected = h.engine().save();
    h.dispatch(Command::Save, &save).unwrap();
    assert!(
        fs::read_to_string(&save)
            .unwrap()
            .contains("storyloom-media-checkpoint-v1")
    );
    h.dispatch(Command::Restart, &save).unwrap();
    h.dispatch(Command::Load, &save).unwrap();
    assert_eq!(h.engine().save(), expected);
    let mut changed = Host::from_bundle(library("changed", source)).unwrap();
    let before = changed.engine().save();
    assert!(changed.dispatch(Command::Load, &save).is_err());
    assert_eq!(changed.engine().save(), before);
    let b = library("first", source);
    let wrong = storyloom_project::MediaCheckpoint::new(&b, "SL1:0123456789abcdef:").unwrap();
    fs::write(&save, wrong.json()).unwrap();
    assert!(h.dispatch(Command::Load, &save).is_err());
    assert_eq!(h.engine().save(), expected);
    fs::write(&save, &expected).unwrap();
    assert!(h.dispatch(Command::Load, &save).is_err());
    assert!(Host::from_bundle(library("invalid", "scene start|room\ngo start")).is_err());
    fs::remove_file(save).unwrap();
}

#[test]
fn custom_notebook_layout_preserves_choice_hit_targets() {
    let source = include_str!("../../../examples/custom-ui.loom");
    let mut h = Host::new(source).unwrap();
    let nofile = path();
    h.dispatch(Command::Advance, &nofile).unwrap();
    let layout = Layout::for_engine(h.engine());
    assert_eq!(layout.ui_cells.len(), 4);
    assert_eq!(layout.buttons.len(), 7);
    for button in &layout.buttons {
        assert_eq!(
            layout.hit(
                button.rect.x + button.rect.w / 2.,
                button.rect.y + button.rect.h / 2.
            ),
            Some(button.command)
        );
    }
    h.dispatch(Command::Choose(2), &nofile).unwrap();
    assert!(h.engine().ui().is_none());
    h.dispatch(Command::Back, &nofile).unwrap();
    assert_eq!(Layout::for_engine(h.engine()).ui_cells.len(), 4);
    let source = "scene start|room\npanel top\nui anchor\nwidget image|map|map|Map\nplace map|0|0|500|500\nwidget advance|next|Go\nplace next|500|500|500|500\nsay A|Hi\nend";
    let h = Host::new(source).unwrap();
    let layout = Layout::for_engine(h.engine());
    assert_eq!(layout.panel.y, 16.);
    assert_eq!(layout.buttons.len(), 5);
}

#[test]
fn compact_anchored_selector_keeps_both_hit_targets() {
    let source = "scene start|room\nui anchor\nwidget slider|s|1|2|Pick\nplace s|0|0|1000|120\nchoice First|end\nchoice Second|end\nscene end|room\nend";
    let h = Host::new(source).unwrap();
    let l = Layout::for_engine(h.engine());
    assert_eq!(l.buttons.len(), 6);
    assert_eq!(l.buttons[4].rect.y, l.ui_cells[0].rect.y);
}

#[test]
fn independent_slots_quick_and_autosave_preserve_other_journals() {
    let base = path();
    let mut h = Host::new(SOURCE).unwrap();
    h.dispatch(Command::Save, &base).unwrap();
    let start = h.engine().save();
    h.dispatch(Command::CycleSlot, &base).unwrap();
    assert_eq!(h.slot_label(), "Slot 1");
    let layout = Layout::for_host(&h);
    for cmd in [Command::CycleSlot, Command::ToggleAutosave] {
        let b = layout.buttons.iter().find(|b| b.command == cmd).unwrap();
        assert_eq!(layout.hit(b.rect.x + 1., b.rect.y + 1.), Some(cmd));
    }
    h.dispatch(Command::Advance, &base).unwrap();
    h.dispatch(Command::Save, &base).unwrap();
    let choice = h.engine().save();
    h.dispatch(Command::Choose(0), &base).unwrap();
    h.dispatch(Command::QuickSave, &base).unwrap();
    let branch = h.engine().save();
    h.dispatch(Command::ToggleAutosave, &base).unwrap();
    assert!(h.autosave_enabled());
    assert!(
        Layout::for_host(&h)
            .buttons
            .iter()
            .any(|b| b.label == "Auto on F8")
    );
    h.dispatch(Command::Advance, &base).unwrap();
    h.dispatch(Command::SaveAuto, &base).unwrap();
    let end = h.engine().save();
    h.dispatch(Command::Load, &base).unwrap();
    assert_eq!(h.engine().save(), choice);
    h.dispatch(Command::QuickLoad, &base).unwrap();
    assert_eq!(h.engine().save(), branch);
    for _ in 0..6 {
        h.dispatch(Command::CycleSlot, &base).unwrap();
    }
    assert_eq!(h.slot_label(), "Quick");
    h.dispatch(Command::CycleSlot, &base).unwrap();
    assert_eq!(h.slot_label(), "Auto");
    assert!(h.dispatch(Command::Save, &base).is_err());
    h.dispatch(Command::Load, &base).unwrap();
    assert_eq!(h.engine().save(), end);
    h.dispatch(Command::CycleSlot, &base).unwrap();
    assert_eq!(h.slot_label(), "Default");
    h.dispatch(Command::Load, &base).unwrap();
    assert_eq!(h.engine().save(), start);
    for suffix in ["", ".slot-1.save", ".quick.save", ".auto.save"] {
        let mut p = base.as_os_str().to_os_string();
        p.push(suffix);
        fs::remove_file(std::path::PathBuf::from(p)).unwrap();
    }
}

#[test]
fn numbered_json_slot_preserves_portable_checkpoint() {
    let base = path().with_extension("json");
    let mut host = Host::new(SOURCE).unwrap();
    host.dispatch(Command::CycleSlot, &base).unwrap();
    host.dispatch(Command::Save, &base).unwrap();
    let mut p = base.as_os_str().to_os_string();
    p.push(".slot-1.json");
    let path = std::path::PathBuf::from(p);
    let saved = storyloom_project::Checkpoint::parse(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(saved.save, host.engine().save());
    host.dispatch(Command::Advance, &base).unwrap();
    host.dispatch(Command::Load, &base).unwrap();
    assert_eq!(saved.save, host.engine().save());
    fs::remove_file(path).unwrap();
}
#[test]
fn native_gallery_profile_and_reading_controls() {
    use storyloom_desktop::{Pacing, Playback};
    let base = path();
    let source = "scene start|room\nsay A|aé\ngo memory\nscene memory|room\nset unlock_m|yes\nsay A|Memory\ngo home\nscene home|room\nsay A|Home\nend";
    let gallery = storyloom_project::GalleryEntry {
        id: "m".into(),
        title: "Memory".into(),
        background: "room".into(),
        description: "Recall".into(),
        unlock: "unlock_m".into(),
        scene: Some("memory".into()),
    };
    let mut host = Host::from_project(storyloom_project::Project {
        title: "Game".into(),
        source: source.into(),
        assets: vec![],
        gallery: vec![gallery],
    })
    .unwrap();
    assert!(host.progress().gallery().len() == 1);
    for (mode, label) in [
        (Playback::Auto, "Auto A"),
        (Playback::Skip, "Skip-read A"),
        (Playback::Off, "Manual A"),
    ] {
        host.dispatch(Command::CyclePlayback, &base).unwrap();
        assert_eq!(host.playback(), mode);
        assert!(
            Layout::for_host(&host)
                .buttons
                .iter()
                .any(|b| b.label == label)
        );
    }
    for (mode, interval) in [
        (Pacing::Readable, 28),
        (Pacing::Slow, 65),
        (Pacing::Instant, 0),
    ] {
        host.dispatch(Command::CyclePacing, &base).unwrap();
        assert_eq!(host.pacing(), mode);
        assert_eq!(host.pacing().interval_ms(), interval);
        assert!(
            Layout::for_host(&host)
                .buttons
                .iter()
                .any(|b| b.label.starts_with(mode.label()))
        );
    }
    host.set_revealed(Some(1));
    assert_eq!(host.shown_text("aé"), "a");
    host.set_revealed(Some(2));
    assert_eq!(host.shown_text("aé"), "aé");
    host.set_revealed(None);
    host.dispatch(Command::ToggleGallery, &base).unwrap();
    assert!(host.gallery_open());
    assert_eq!(host.primary(), Command::ReplayMemory);
    assert_eq!(host.gallery_index(), 0);
    assert_eq!(Layout::for_host(&host).buttons.len(), 4);
    host.dispatch(Command::GalleryNext, &base).unwrap();
    host.dispatch(Command::GalleryPrevious, &base).unwrap();
    assert!(host.dispatch(Command::ReplayMemory, &base).is_err());
    assert!(host.dispatch(Command::Save, &base).is_err());
    host.dispatch(Command::ToggleGallery, &base).unwrap();
    host.dispatch(Command::Advance, &base).unwrap();
    host.dispatch(Command::Advance, &base).unwrap();
    let home = host.engine().save();
    host.dispatch(Command::QuickSave, &base).unwrap();
    let profile = host.progress().json();
    host.dispatch(Command::Restart, &base).unwrap();
    assert!(host.progress().seen(host.engine()));
    host.dispatch(Command::QuickLoad, &base).unwrap();
    assert_eq!(host.engine().save(), home);
    host.dispatch(Command::ToggleGallery, &base).unwrap();
    host.dispatch(Command::ReplayMemory, &base).unwrap();
    assert!(host.progress().replaying());
    assert!(host.dispatch(Command::Back, &base).is_err());
    assert!(host.dispatch(Command::SaveAuto, &base).is_err());
    assert!(
        Layout::for_host(&host)
            .buttons
            .iter()
            .any(|b| b.command == Command::ReturnReplay)
    );
    host.dispatch(Command::Advance, &base).unwrap();
    assert!(!host.progress().replaying());
    assert_eq!(host.engine().save(), home);
    assert_eq!(host.progress().json(), profile);
    host.dispatch(Command::ToggleGallery, &base).unwrap();
    host.dispatch(Command::ReplayMemory, &base).unwrap();
    host.dispatch(Command::ReturnReplay, &base).unwrap();
    assert_eq!(host.engine().save(), home);
    let cp = host.checkpoint();
    let mut reopened = Host::from_checkpoint(cp).unwrap();
    reopened.restore_progress(&profile).unwrap();
    assert_eq!(reopened.progress().json(), profile);
    assert!(reopened.restore_progress("bad").is_err());
    let mut p = base.as_os_str().to_os_string();
    p.push(".quick.save");
    fs::remove_file(std::path::PathBuf::from(p)).unwrap();
}
