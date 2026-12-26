//! **The repair question, asked both ways** (task `00374`, step 4).
//!
//! The thinking switch has to be priced on real lines before it can be routed on, because the repair leg is the one
//! that pays for it: the recorded run spent **32.0 s** a line over **246** rows. This probe takes lines from a file,
//! asks the repair question with the switch as the command line names it, and reports the wall time and whether the
//! answer passes [`restore::answer`] — so the routing decision rests on a figure and not on an opinion.
//!
//! `cargo run -p cli --example repair_probe -- <lines.tsv> <on|off>`
//!
//! Each line of the file is `name<TAB>rule<TAB>text`. The probe is **text only** — it carries no crop, so every ask is
//! the page-disagrees case — which means the figure it buys is the *time* and whether the answer *passes the check*,
//! and not the accuracy of a repair on a located page.

use chunk::restore::{self, Ask};
use llm::{Config, Message};

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().unwrap_or_else(|| "lines.tsv".to_string());
    let thinking = !args.next().unwrap_or_else(|| "on".to_string()).eq_ignore_ascii_case("off");
    // **The temperature is the reader's variable, not this file's** (`00376`): the question of whether a warmer
    // answer arrives where a cold one came back empty is measured by moving it, and the two figures are taken on the
    // same lines. `DATA_CRUNCHER_REPAIR_TEMPERATURE`, defaulting to **0.0**, the level the repair leg runs at.
    let temperature: f64 = std::env::var("DATA_CRUNCHER_REPAIR_TEMPERATURE")
        .ok()
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(0.0);

    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("reading {path}: {error}"));

    let mut config = Config::from_environment();
    config.thinking = thinking;

    let mut passed = 0usize;
    let mut asked = 0usize;
    let mut seconds = 0.0f64;

    for record in text.lines().filter(|line| !line.trim().is_empty()) {
        let mut fields = record.split('\t');
        let (name, rule, line) = match (fields.next(), fields.next(), fields.next()) {
            (Some(name), Some(rule), Some(line)) => (name.to_string(), rule.to_string(), line.to_string()),
            _ => continue,
        };

        let ask = Ask {
            // The rule is a `&'static str` on the ask, and the probe reads it off the file, so it is boxed.
            rule: Box::leak(rule.into_boxed_str()),
            line: line.clone(),
            printed: None,
            thinking: restore::thinks(&line),
        };

        let started = std::time::Instant::now();
        let answer = llm::complete(&config, &[Message::user(restore::question(&ask))], temperature, Some(restore::budget(&line)));
        let elapsed = started.elapsed().as_secs_f64();
        asked += 1;
        seconds += elapsed;

        let verdict = match answer {
            Ok(completion) => match restore::answer(&line, &completion.content) {
                Ok(corrected) => {
                    passed += 1;
                    format!("passed ({})", corrected.chars().count())
                }
                Err(refusal) => refusal.reason().to_string(),
            },
            Err(cause) => format!("the endpoint failed: {cause}"),
        };

        println!("{name}\t{}\t{:.1}s\t{verdict}", line.chars().count(), elapsed);
    }

    if asked > 0 {
        println!(
            "-- thinking {} at temperature {temperature} : {passed} of {asked} passed, {:.1} s a line",
            if thinking { "on" } else { "off" },
            seconds / asked as f64
        );
    }
}