//! Worked examples of `docs/pages/examples.md`. Each Rust block calls the library, and its printed
//! line must equal the text block under it. The Python block must call the same function with the
//! same numbers. The page is read at run time from `CARGO_MANIFEST_DIR`.

use ricemath_fluid_friction::duct_laminar::rectangular_laminar_product;
use ricemath_fluid_friction::{Error, colebrook, darcy_weisbach, laminar, one_phase_dp};
use std::path::PathBuf;

struct Example {
    title: String,
    rust: String,
    python: String,
    shown: String,
}

/// Reads the page. Returns `None` when the `docs/pages` folder is not in this copy of the crate.
fn page_text() -> Option<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/pages").is_dir() {
        println!("docs/pages is not in this copy: worked examples are not checked");
        return None;
    }
    let path = root.join("docs/pages/examples.md");
    Some(std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
}

/// Splits the page into examples: a `## ` heading, a rust block, a python block and a text block.
fn parse(page: &str) -> Vec<Example> {
    let mut found = Vec::new();
    let mut title = String::new();
    let mut rust = String::new();
    let mut python = String::new();
    let mut open: Option<(String, String)> = None;
    for line in page.lines() {
        if let Some((kind, body)) = open.as_mut() {
            if line.trim() == "```" {
                match kind.as_str() {
                    "rust" => rust = body.clone(),
                    "python" => python = body.clone(),
                    "text" => found.push(Example {
                        title: title.clone(),
                        rust: core::mem::take(&mut rust),
                        python: core::mem::take(&mut python),
                        shown: body.trim_end().to_string(),
                    }),
                    _ => {}
                }
                open = None;
            } else {
                body.push_str(line);
                body.push('\n');
            }
        } else if let Some(kind) = line.strip_prefix("```") {
            open = Some((kind.trim().to_string(), String::new()));
        } else if let Some(heading) = line.strip_prefix("## ") {
            title = heading.to_string();
        }
    }
    found
}

/// Runs the call in a rust block and returns the text its `println!` prints.
fn run_rust(code: &str) -> Result<String, String> {
    let line = code
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("let ") && l.contains('('))
        .ok_or("no call line")?;
    let (_, call) = line.split_once(" = ").ok_or("no assignment")?;
    let call = call.trim_end_matches(';').trim_end_matches('?');
    let (name, rest) = call.split_once('(').ok_or("no argument list")?;
    let args: Vec<f64> = rest
        .trim_end_matches(')')
        .split(',')
        .map(|a| a.trim().parse::<f64>().map_err(|e| format!("{a}: {e}")))
        .collect::<Result<_, _>>()?;
    let value: Result<f64, Error> = match (name, args.as_slice()) {
        ("colebrook", [re, ed]) => colebrook(*re, *ed),
        ("darcy_weisbach", [fd, l, d, rho, v]) => darcy_weisbach(*fd, *l, *d, *rho, *v),
        ("one_phase_dp", [m, rho, mu, d, roughness, l]) => {
            one_phase_dp(*m, *rho, *mu, *d, *roughness, *l)
        }
        ("laminar", [re]) => laminar(*re),
        ("rectangular_laminar_product", [ratio]) => rectangular_laminar_product(*ratio),
        _ => {
            return Err(format!(
                "no dispatch for {name} with {} numbers",
                args.len()
            ));
        }
    };
    let value = value.map_err(|e| e.to_string())?;
    let printed = code
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("println!(\""))
        .ok_or("no println")?;
    let template = printed
        .trim_start_matches("println!(\"")
        .split('"')
        .next()
        .unwrap_or_default();
    // The placeholder is `{name:.N}`; N is the number of decimals.
    let open = template.find('{').ok_or("no placeholder")?;
    let close = template[open..].find('}').ok_or("no placeholder end")? + open;
    let spec = &template[open + 1..close];
    let decimals: usize = spec
        .rsplit_once(":.")
        .and_then(|(_, d)| d.parse().ok())
        .ok_or("placeholder needs :.N")?;
    Ok(format!(
        "{}{value:.decimals$}{}",
        &template[..open],
        &template[close + 1..]
    ))
}

/// Returns the list of problems on the page; an empty list means every example is right.
fn problems(page: &str) -> Vec<String> {
    let mut out = Vec::new();
    let examples = parse(page);
    if !(3..=6).contains(&examples.len()) {
        out.push(format!("{} examples, need 3 to 6", examples.len()));
    }
    for ex in &examples {
        match run_rust(&ex.rust) {
            Err(e) => out.push(format!("{}: {e}", ex.title)),
            Ok(got) if got != ex.shown => {
                out.push(format!("{}: shown {:?}, got {:?}", ex.title, ex.shown, got));
            }
            Ok(_) => {}
        }
        // The python block names the same function and the same numbers as the rust block.
        let call = ex
            .rust
            .lines()
            .map(str::trim)
            .find(|l| l.starts_with("let ") && l.contains('('))
            .unwrap_or_default();
        let call = call.split_once(" = ").map_or("", |(_, c)| c);
        let call = call.trim_end_matches(';').trim_end_matches('?');
        let want = format!("friction.{call}");
        if !ex.python.contains(&want) {
            out.push(format!("{}: python block lacks {want}", ex.title));
        }
    }
    out
}

// Given the examples page, when each rust block runs, then it prints the text block under it.
// Given the examples page, when its python blocks are read, then each calls the rust function with the same numbers.
#[test]
fn worked_examples_print_the_shown_result() {
    let Some(page) = page_text() else { return };
    assert_eq!(problems(&page), Vec::<String>::new());
}

// Given a wrong number in an example, when the check runs, then it reports the example.
#[test]
fn wrong_number_in_an_example_fails() {
    let Some(page) = page_text() else { return };
    let wrong = page.replacen("40000.0 Pa", "40001.0 Pa", 1);
    assert_ne!(wrong, page, "the page shows 40000.0 Pa");
    assert_eq!(problems(&wrong).len(), 1, "{:?}", problems(&wrong));
}

// Prints the examples page results for the page writer. Run it with --ignored --nocapture.
#[test]
#[ignore = "prints the results for the page writer"]
fn print_worked_example_results() {
    let Some(page) = page_text() else { return };
    for ex in parse(&page) {
        println!("RESULT\t{}\t{:?}", ex.title, run_rust(&ex.rust));
    }
}
