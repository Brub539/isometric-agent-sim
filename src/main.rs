//! isosim: train brains, let peoples breed, and measure both. `isosim` alone lists what it can do.

use std::process::ExitCode;

mod cli;

const HELP: &str = "\
isosim train [OUT] [SEED] [until-done | blind | PART]
                                               train a brain on all cores, then open the page with it;
                                               until-done: until people no longer gain by it
isosim page OUT                                open the page with the brains of a run
isosim breed OUT STOCK SEED DAYS [lottery]     peoples with these brains live and breed
isosim exam [PART] STOCK...                    how each brain fares, on the same fresh islands
isosim judge OUT TRAINING...                   how trainings fare beside chance and written rules, for the page
isosim moments STOCK...                        what they do in the same moment when one thing is changed
isosim learned                                 what a training changed in how the page's people live
isosim surprises STOCK                         what they do in some circumstances and not in others
isosim habits STOCK...                         how people walk, and what they do for nothing
isosim parts STOCK [PART...]                   what each part of the mind and of the world is worth
isosim skills                                  what each skill is worth to written rules
isosim speed STOCK                             steps a second";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or_default();
    let done = match args.first().map(String::as_str) {
        Some("train") => cli::train::run(rest),
        Some("page") if !rest.is_empty() => cli::page::run(rest[0].as_ref(), true),
        Some("breed") if rest.len() >= 4 => cli::breed::run(rest),
        Some("exam") if !rest.is_empty() => cli::exam::run(rest),
        Some("judge") if rest.len() >= 2 => cli::judge::run(rest),
        Some("moments") if !rest.is_empty() => cli::moments::run(rest),
        Some("surprises") if !rest.is_empty() => cli::surprises::run(&rest[0]),
        Some("habits") if !rest.is_empty() => cli::habits::run(rest),
        Some("parts") if !rest.is_empty() => cli::exam::parts(rest),
        Some("skills") => cli::skills::run(),
        Some("learned") => cli::learned::run(),
        Some("speed") if !rest.is_empty() => cli::speed::run(&rest[0]),
        _ => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}
