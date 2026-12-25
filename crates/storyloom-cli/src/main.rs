use std::{env, fs, process::ExitCode};
use storyloom_core::{Action, Engine, Story, View};

fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    match args {
        [command, file] if command == "validate" => {
            let story = Story::parse(&fs::read_to_string(file)?)?;
            Engine::new(story)?;
            println!("Story valid");
        }
        [command, file] if command == "validate-project" => {
            let project = storyloom_project::Project::parse(&storyloom_project::read_text(std::path::Path::new(file), storyloom_project::FILE_LIMIT)?)?;
            Engine::new(Story::parse(&project.source)?)?;
            println!("Project valid");
        }
        [command, file] if command == "validate-bundle" => {
            let bundle = storyloom_project::MediaBundle::open(std::path::Path::new(file))?;
            Engine::new(Story::parse(&bundle.project().source)?)?;
            println!("Bundle valid {}",bundle.revision());
        }
        [command, file, actions @ ..] if command == "replay" => {
            let story = Story::parse(&fs::read_to_string(file)?)?;
            let mut engine = Engine::new(story)?;
            for action in actions {
                if action == "back" {
                    engine.rollback()?;
                } else {
                    engine.apply(if action == "next" {
                        Action::Advance
                    } else {
                        Action::Choose(action.parse()?)
                    })?;
                }
            }
            println!("Background: {}", engine.background());
            match engine.view() {
                View::Dialogue { speaker, text } => println!("{speaker}: {text}"),
                View::Choices(items) => {
                    for (i, item) in items.iter().enumerate() {
                        println!("{i}: {}", item.text);
                    }
                }
                View::End => println!("End"),
            }
            println!("Save: {}", engine.save());
        }
        _ => return Err(
            "usage: storyloom validate FILE | storyloom validate-project FILE | storyloom validate-bundle FILE | storyloom replay FILE [next|back|CHOICE_INDEX]..."
                .into(),
        ),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
