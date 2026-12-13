use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::str::FromStr;

use miautar::{Config, Hue, Miautar, Options, Shape, normalize_name};

const HELP: &str = "miautar: deterministic clay avatars from any name

USAGE:
    miautar <name> [options]
    miautar --stdin -d <dir> [options]

OUTPUT:
    -o, --output <file>         Write to a file; .svg or .png picks the format
    -f, --format <svg|png>      Output format (default: svg, or from --output)
    -s, --size <px>             PNG width in pixels (default 256), or SVG width/height
    -d, --dir <dir>             Batch output directory (with --stdin)
        --stdin                 Read one name per line from stdin

LOOK:
        --background <name>     none, square, rounded, circle (default: square)
        --background-color <#hex>
        --expression <name>     idle, thinking, listening, happy, sad (default: idle)
        --shape <name>          Lock the shape, see --traits
        --hue <name>            Lock the color, see --traits
        --title <text>          Accessible name embedded in the SVG
        --animate               Embed a CSS blink (SVG only)
        --no-normalize          Hash the name as given (case and spaces kept)

INFO:
        --describe              Print the shape and color instead of an image
        --traits                List every shape and color
    -h, --help                  Show this help
    -V, --version               Show the version
";

#[derive(Clone, Copy, PartialEq)]
enum Format {
    Svg,
    Png,
}

struct Cli {
    name: Option<String>,
    output: Option<PathBuf>,
    format: Option<Format>,
    size: Option<u32>,
    dir: Option<PathBuf>,
    stdin: bool,
    describe: bool,
    options: Options,
    config: Config,
}

fn say(text: &str) {
    let mut stdout = io::stdout().lock();
    let _ = stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush());
}

fn value(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, String> {
    args.next().ok_or_else(|| format!("{flag} needs a value"))
}

fn parsed<T: FromStr<Err: ToString>>(raw: &str) -> Result<T, String> {
    raw.parse().map_err(|e: T::Err| e.to_string())
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Option<Cli>, String> {
    let mut cli = Cli {
        name: None,
        output: None,
        format: None,
        size: None,
        dir: None,
        stdin: false,
        describe: false,
        options: Options::new(),
        config: Config::new(),
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let (flag, inline) = match arg.split_once('=') {
            Some((flag, rest)) if flag.starts_with("--") => {
                (flag.to_string(), Some(rest.to_string()))
            }
            _ => (arg.clone(), None),
        };
        let mut take = |flag: &str| match inline.clone() {
            Some(v) => Ok(v),
            None => value(&mut args, flag),
        };
        match flag.as_str() {
            "-h" | "--help" => {
                say(HELP);
                return Ok(None);
            }
            "-V" | "--version" => {
                say(&format!(
                    "miautar {} (generation {})\n",
                    env!("CARGO_PKG_VERSION"),
                    miautar::GENERATION
                ));
                return Ok(None);
            }
            "--traits" => {
                say(&format!(
                    "shape {}\nhue   {}\n",
                    Shape::ALL.map(Shape::name).join(", "),
                    Hue::ALL.map(Hue::name).join(", ")
                ));
                return Ok(None);
            }
            "-o" | "--output" => cli.output = Some(take(&flag)?.into()),
            "-f" | "--format" => {
                cli.format = Some(match take(&flag)?.to_ascii_lowercase().as_str() {
                    "svg" => Format::Svg,
                    "png" => Format::Png,
                    other => return Err(format!("unknown format `{other}`, expected svg or png")),
                })
            }
            "-s" | "--size" => {
                let raw = take(&flag)?;
                let size: u32 = raw
                    .parse()
                    .map_err(|_| format!("--size expects a number, got `{raw}`"))?;
                cli.size = Some(size.clamp(8, 4096));
            }
            "-d" | "--dir" => cli.dir = Some(take(&flag)?.into()),
            "--stdin" => cli.stdin = true,
            "--describe" => cli.describe = true,
            "--background" => cli.options.background = parsed(&take(&flag)?)?,
            "--background-color" => cli.options.background_color = Some(parsed(&take(&flag)?)?),
            "--expression" => cli.options.expression = parsed(&take(&flag)?)?,
            "--shape" => cli.config.shape = Some(parsed(&take(&flag)?)?),
            "--hue" => cli.config.hue = Some(parsed(&take(&flag)?)?),
            "--title" => cli.options.title = Some(take(&flag)?),
            "--animate" => cli.options.animate = true,
            "--no-normalize" => cli.config.normalize = false,
            _ if arg.starts_with('-') && arg.len() > 1 => {
                return Err(format!("unknown option `{arg}`, see --help"));
            }
            _ if cli.name.is_none() => cli.name = Some(arg),
            _ => return Err(format!("unexpected argument `{arg}`")),
        }
    }
    Ok(Some(cli))
}

fn resolve_format(cli: &Cli) -> Result<Format, String> {
    let from_extension = cli.output.as_ref().and_then(|path| {
        match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "svg" => Some(Format::Svg),
            "png" => Some(Format::Png),
            _ => None,
        }
    });
    match (cli.format, from_extension, &cli.output) {
        (Some(a), Some(b), _) if a != b => {
            Err("--format contradicts the --output extension".into())
        }
        (Some(format), _, _) => Ok(format),
        (None, Some(format), _) => Ok(format),
        (None, None, Some(path)) => Err(format!(
            "cannot infer a format from `{}`; use .svg, .png or --format",
            path.display()
        )),
        (None, None, None) => Ok(Format::Svg),
    }
}

fn encode(miautar: &Miautar, cli: &Cli, format: Format) -> Result<Vec<u8>, String> {
    match format {
        Format::Svg => {
            let mut options = cli.options.clone();
            options.size = cli.size;
            Ok(miautar.render(&options).into_bytes())
        }
        Format::Png => miautar
            .png(&cli.options, cli.size.unwrap_or(256))
            .map_err(|e| e.to_string()),
    }
}

fn describe(name: &str, miautar: &Miautar) -> String {
    format!("{name}\tshape={} hue={}", miautar.shape(), miautar.hue())
}

fn file_stem(name: &str, normalize: bool) -> String {
    let base = if normalize {
        normalize_name(name)
    } else {
        name.to_string()
    };
    let stem: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .take(200)
        .collect();
    if stem.is_empty() || stem.chars().all(|c| c == '.') {
        "_".to_string()
    } else {
        stem
    }
}

fn batch(cli: &Cli) -> Result<(), String> {
    let dir = cli.dir.clone().ok_or("--stdin needs --dir")?;
    let format = match cli.format {
        Some(format) => format,
        None => Format::Svg,
    };
    let extension = if format == Format::Png { "png" } else { "svg" };
    let mut names = Vec::new();
    let mut seen = BTreeSet::new();
    for line in io::stdin().lock().lines() {
        let line = line.map_err(|e| format!("reading stdin: {e}"))?;
        let name = line.trim().to_string();
        if !name.is_empty() && seen.insert(name.clone()) {
            names.push(name);
        }
    }
    let mut files: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for name in &names {
        let stem = file_stem(name, cli.config.normalize).to_lowercase();
        files.entry(stem).or_default().push(name.clone());
    }
    let clashes: Vec<String> = files
        .iter()
        .filter(|(_, owners)| {
            let distinct: BTreeSet<String> = owners
                .iter()
                .map(|n| {
                    if cli.config.normalize {
                        normalize_name(n)
                    } else {
                        n.clone()
                    }
                })
                .collect();
            distinct.len() > 1
        })
        .map(|(stem, owners)| format!("  {stem}.{extension}: {}", owners.join(" | ")))
        .collect();
    if !clashes.is_empty() {
        return Err(format!(
            "these names map to the same file, nothing was written:\n{}",
            clashes.join("\n")
        ));
    }
    fs::create_dir_all(&dir).map_err(|e| format!("creating {}: {e}", dir.display()))?;
    let mut written = BTreeSet::new();
    for name in &names {
        let stem = file_stem(name, cli.config.normalize);
        if !written.insert(stem.to_lowercase()) {
            continue;
        }
        let miautar = Miautar::with_config(name, &cli.config);
        if cli.describe {
            say(&format!("{}\n", describe(name, &miautar)));
            continue;
        }
        let path = dir.join(format!("{stem}.{extension}"));
        fs::write(&path, encode(&miautar, cli, format)?)
            .map_err(|e| format!("writing {}: {e}", path.display()))?;
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let Some(cli) = parse(std::env::args().skip(1))? else {
        return Ok(());
    };
    if cli.stdin {
        return batch(&cli);
    }
    let name = cli.name.clone().ok_or("missing <name>, see --help")?;
    let miautar = Miautar::with_config(&name, &cli.config);
    if cli.describe {
        say(&format!("{}\n", describe(&name, &miautar)));
        return Ok(());
    }
    let format = resolve_format(&cli)?;
    let bytes = encode(&miautar, &cli, format)?;
    match &cli.output {
        Some(path) => {
            fs::write(path, bytes).map_err(|e| format!("writing {}: {e}", path.display()))
        }
        None => {
            let mut stdout = io::stdout().lock();
            if format == Format::Png && stdout.is_terminal() {
                return Err(
                    "refusing to write PNG bytes to a terminal; use -o file.png or a pipe".into(),
                );
            }
            stdout.write_all(&bytes).map_err(|e| e.to_string())?;
            if format == Format::Svg {
                stdout.write_all(b"\n").map_err(|e| e.to_string())?;
            }
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("miautar: {message}");
            ExitCode::FAILURE
        }
    }
}
