use regex_syntax::Parser;
use regex_syntax::hir::{Hir, HirKind, Class};
use std::io::{BufWriter, Write};
use std::fs::File;
use std::collections::HashSet;
use clap::Parser as ClapParser;

#[derive(ClapParser, Debug)]
#[command(
    name = "wordlist_gen",
    about = "Generate a wordlist from a regex pattern",
    version = "1.0"
)]
struct Cli {
    #[arg(short, long)]
    regex: String,

    #[arg(short, long, default_value = "wordlist.txt")]
    output: String,

    #[arg(short, long, default_value_t = 5)]
    max_repeat: usize,
}

fn parse_regex(regex: &str) -> Result<Hir, Box<dyn std::error::Error>> {
    let hir = Parser::new().parse(regex)?;
    Ok(hir)
}

fn enumerate(hir: &Hir, max_repeat: usize, cap_hit: &mut bool) -> Vec<String> {
    match hir.kind() {
        HirKind::Literal(lit) => {
            vec![String::from_utf8_lossy(&lit.0).to_string()]
        }

        HirKind::Concat(children) => {
            let mut results = vec![String::new()];
            for child in children {
                let child_words = enumerate(child, max_repeat, cap_hit);
                results = results
                    .iter()
                    .flat_map(|prefix| {
                        child_words.iter().map(move |suffix| format!("{}{}", prefix, suffix))
                    })
                    .collect();
            }  
            results
        }

        HirKind::Alternation(branches) => {
            branches.iter().flat_map(|b| enumerate(b, max_repeat, cap_hit)).collect()
        }

        HirKind::Class(class) => match class {
            Class::Unicode(cls) => cls
                .ranges()
                .iter()
                .flat_map(|r| (r.start()..=r.end()).map(|c| c.to_string()))
                .collect(),
            Class::Bytes(cls) => cls
                .ranges()
                .iter()
                .flat_map(|r| (r.start()..=r.end()).map(|b| (b as char).to_string()))
                .collect(),
        },

        HirKind::Repetition(rep) => {
            let min = rep.min as usize;
            let max = match rep.max {
                Some(m) => {
                    let capped = (m as usize).min(max_repeat);
                    if m as usize > max_repeat {
                        *cap_hit = true;
                    }
                    capped
                },
                None => {
                    *cap_hit = true;
                    max_repeat
                },
            };
        
            let base = enumerate(&rep.sub, max_repeat, cap_hit);
            let mut results = Vec::new();

            for count in min..=max {
                let mut repeated = vec![String::new()];
                for _ in 0..count {
                    repeated = repeated
                        .iter()
                        .flat_map(|prefix| {
                            base.iter().map(move |suffix| format!("{}{}", prefix, suffix))
                        })
                        .collect();
                }
                results.extend(repeated);
            }
            results
        }

        HirKind::Capture(capture) => enumerate(&capture.sub, max_repeat, cap_hit),

        HirKind::Empty => vec![String::new()],

        _ => vec![String::new()],
    }
}

fn write_wordlist(words: Vec<String>, output_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::create(output_path)?;
    let mut writer = BufWriter::new(file);

    for word in &words {
        writeln!(writer, "{}", word)?;
    }

    writer.flush()?;
    println!("Wrote {} words to '{}'", words.len(), output_path);
    Ok(())
}
fn generate_wordlist(regex: String, output_path: &str, max_repeat: usize) -> Result<(), Box<dyn std::error::Error>> {
    let hir = parse_regex(&regex)?;

    let mut cap_hit = false;
    let words = enumerate(&hir, max_repeat, &mut cap_hit);

    if cap_hit {
        eprintln!(
            "Warning: unbounded or large repetition was capped at {}. \
            Increase max_repeat for more results.",
            max_repeat
        )
    }

    let mut seen = HashSet::new();
    let words: Vec<String> = words
        .into_iter()
        .filter(|w| seen.insert(w.clone()))
        .collect();
    
    if words.is_empty() {
        eprintln!("Warning: no words were generated for regex '{}'", regex);
        return Ok(());
    }
    write_wordlist(words, output_path)?;
    Ok(())
}

fn main() {
    let cli = Cli::parse();

    match generate_wordlist(cli.regex, &cli.output, cli.max_repeat) {
        Ok(_) => println!("Done!"),
        Err(e) => eprintln!("Error: {}", e),
    }
}
