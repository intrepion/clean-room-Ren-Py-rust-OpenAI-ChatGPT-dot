"""Bounded semantic mutation checks in an isolated copy, never production source."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

root = Path(__file__).resolve().parent.parent
mutations = [
    ("condition inverted", "self.variables.get(key) == Some(value)", "self.variables.get(key) != Some(value)"),
    ("choice index ignored", ".get(index)", ".get(0 * index)"),
    ("rollback keeps last action", "self.actions.len() - 1", "self.actions.len()"),
    ("numeric add becomes subtract", ".checked_add(*amount)", ".checked_sub(*amount)"),
    ("one-shot sound persists", "next.audio.sound = None;", "// Mutated: sound cue persists"),
    ("panel position ignored", "self.panel = *panel;", "self.panel = PanelPlacement::Bottom;"),
    ("rig cue suppressed", "r.cue = true;", "r.cue = false;"),
    ("conditional widget inverted", "self.variables.get(key) == Some(expected)", "self.variables.get(key) != Some(expected)"),
    ("script discards state", "self.variables = vars;", "let _ = vars;"),
    ("locale renders untranslated text", "self.translate(&self.locale, text)", 'self.translate("default", text)'),
    ("call returns to wrong interaction", "self.pc = pc;", "self.pc = pc.saturating_add(1);"),
    ("reusable panel omitted", "self.ui = Some(story.ui_templates[name].clone());", "let _ = name; self.ui = None;"),
]
with tempfile.TemporaryDirectory(prefix="storyloom-mutation-") as directory:
    path = Path(directory)
    for name in ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml"]:
        shutil.copyfile(root / name, path / name)
    for name in ["crates", "examples"]:
        shutil.copytree(root / name, path / name)
    source = path / "crates/storyloom-core/src/lib.rs"
    original = source.read_text()
    env = {**os.environ, "CARGO_TARGET_DIR": str(root / "target/mutation-smoke")}
    for name, old, new in mutations:
        if original.count(old) != 1:
            raise SystemExit(f"Mutation anchor changed: {name}")
        source.write_text(original.replace(old, new))
        result = subprocess.run(["cargo", "test", "--locked", "-p", "storyloom-core"], cwd=path, env=env, capture_output=True, text=True)
        if result.returncode == 0 or "test result: FAILED" not in result.stdout:
            raise SystemExit(f"Mutant not caught by a test: {name}\n{result.stdout}\n{result.stderr}")
        print(f"Killed: {name}")
    source.write_text(original)
    subprocess.run(["cargo", "test", "--locked", "-p", "storyloom-core"], cwd=path, env=env, check=True)
