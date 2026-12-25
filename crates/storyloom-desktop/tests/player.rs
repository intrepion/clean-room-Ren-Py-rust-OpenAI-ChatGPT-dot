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
    fs::write(&save, "x".repeat(1101)).unwrap();
    assert!(host.dispatch(Command::Load, &save).is_err());
    assert_eq!(host.engine().save(), old);
    fs::remove_file(save).unwrap();
}
