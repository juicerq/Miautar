use std::fmt::Write;

use miautar::{
    Background, Color, Config, Expression, Miautar, Options, Overrides, Style, TRAIT_KEYS,
    named_position, variant_names,
};

fn read_u32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn fields(bytes: &[u8]) -> Result<Vec<(&str, &str)>, String> {
    let mut out = Vec::new();
    let mut at = 0;
    let text = |start: usize, len: usize| -> Result<&str, String> {
        let slice = bytes.get(start..start + len).ok_or("truncated request")?;
        std::str::from_utf8(slice).map_err(|_| "request is not valid UTF-8".to_string())
    };
    while at < bytes.len() {
        let key_len = read_u32(bytes, at).ok_or("truncated request")? as usize;
        let key = text(at + 4, key_len)?;
        at += 4 + key_len;
        let value_len = read_u32(bytes, at).ok_or("truncated request")? as usize;
        let value = text(at + 4, value_len)?;
        at += 4 + value_len;
        out.push((key, value));
    }
    Ok(out)
}

fn number(key: &str, value: &str) -> Result<f64, String> {
    let bits = value
        .strip_prefix('#')
        .and_then(|hex| u64::from_str_radix(hex, 16).ok())
        .ok_or_else(|| format!("`{key}` must be an encoded number, got `{value}`"))?;
    let number = f64::from_bits(bits);
    if number.is_finite() {
        Ok(number)
    } else {
        Err(format!("`{key}` must be finite"))
    }
}

fn flag(key: &str, value: &str) -> Result<bool, String> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(format!("`{key}` must be true or false, got `{value}`")),
    }
}

struct Request {
    command: String,
    name: Option<String>,
    config: Config,
    options: Options,
}

fn request(bytes: &[u8]) -> Result<Request, String> {
    let mut command = None;
    let mut name = None;
    let mut config = Config::new();
    let mut overrides = Overrides::new();
    let mut options = Options::new();
    for (key, value) in fields(bytes)? {
        match key {
            "command" => command = Some(value.to_string()),
            "name" => name = Some(value.to_string()),
            "normalize" => config.normalize = flag(key, value)?,
            "mixed" => config.mixed = flag(key, value)?,
            "hue" => config.hue = Some(number(key, value)?),
            "style" => options.style = value.parse::<Style>().map_err(|e| e.to_string())?,
            "background" => {
                options.background = value.parse::<Background>().map_err(|e| e.to_string())?
            }
            "backgroundColor" => {
                options.background_color = Some(value.parse::<Color>().map_err(|e| e.to_string())?)
            }
            "expression" => {
                options.expression = value.parse::<Expression>().map_err(|e| e.to_string())?
            }
            "size" => {
                options.size = Some(
                    value
                        .parse()
                        .map_err(|_| format!("`size` must be a whole number, got `{value}`"))?,
                )
            }
            "title" => options.title = Some(value.to_string()),
            "animate" => options.animate = flag(key, value)?,
            "contrast" => options.contrast = flag(key, value)?,
            "rig" => options.rig = flag(key, value)?,
            "idPrefix" => options.id_prefix = Some(value.to_string()),
            _ => match key.strip_prefix("trait.") {
                Some(trait_key) if TRAIT_KEYS.contains(&trait_key) => {
                    let mut positions = Vec::new();
                    for token in value.split(',').filter(|token| !token.is_empty()) {
                        let position = if token.starts_with('#') {
                            number(key, token)?
                        } else {
                            named_position(trait_key, token).ok_or_else(|| {
                                format!("invalid value `{token}` for trait `{trait_key}`")
                            })?
                        };
                        positions.push(position);
                    }
                    overrides = overrides.narrow(trait_key, positions);
                }
                Some(trait_key) => return Err(format!("unknown trait `{trait_key}`")),
                None => return Err(format!("unknown field `{key}`")),
            },
        }
    }
    config.overrides = overrides;
    Ok(Request {
        command: command.ok_or("missing command")?,
        name,
        config,
        options,
    })
}

fn describe(m: &Miautar) -> String {
    let [left, right] = m.iris();
    format!(
        "hue=#{:016x}\nfur={}\npattern={}\nhead={}\nears={}\neyes={}\niris={},{}\nnose={}\nmouth={}\nwhiskers={}\nblush={}",
        m.hue().to_bits(),
        m.fur(),
        m.pattern(),
        m.head(),
        m.ears(),
        m.eye_style(),
        left,
        right,
        m.nose(),
        m.mouth(),
        m.whiskers(),
        m.blush()
    )
}

fn vocabulary() -> String {
    let join = |names: Vec<&str>| names.join(",");
    let mut out = format!(
        "version={}\ngeneration={}\nstyle={}\nbackground={}\nexpression={}\n",
        env!("CARGO_PKG_VERSION"),
        miautar::GENERATION,
        join(Style::ALL.iter().map(|s| s.name()).collect()),
        join(Background::ALL.iter().map(|b| b.name()).collect()),
        join(Expression::ALL.iter().map(|e| e.name()).collect()),
    );
    for key in TRAIT_KEYS {
        let names = variant_names(key)
            .map(|names| names.join(","))
            .unwrap_or_default();
        writeln!(out, "trait.{key}={names}").expect("write to String");
    }
    out
}

pub fn handle(bytes: &[u8]) -> Result<String, String> {
    let request = request(bytes)?;
    if request.command == "vocabulary" {
        return Ok(vocabulary());
    }
    let name = request.name.as_deref().ok_or("missing name")?;
    let miautar = Miautar::with_config(name, &request.config);
    match request.command.as_str() {
        "svg" => Ok(miautar.render(&request.options)),
        "dataUri" => Ok(miautar.data_uri(&request.options)),
        "describe" => Ok(describe(&miautar)),
        other => Err(format!("unknown command `{other}`")),
    }
}

fn leak(bytes: Vec<u8>) -> u64 {
    let boxed = bytes.into_boxed_slice();
    let len = boxed.len();
    let ptr = Box::into_raw(boxed) as *mut u8;
    ((ptr as usize as u64) << 32) | len as u64
}

#[unsafe(no_mangle)]
pub extern "C" fn miautar_alloc(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()) as *mut u8
}

/// # Safety
/// `ptr` and `len` must come from `miautar_alloc` or a `miautar_call` result, freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn miautar_free(ptr: *mut u8, len: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) });
}

/// # Safety
/// `ptr` and `len` must describe a live buffer returned by `miautar_alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn miautar_call(ptr: *const u8, len: usize) -> u64 {
    let input = unsafe { std::slice::from_raw_parts(ptr, len) };
    let mut out = Vec::new();
    match handle(input) {
        Ok(text) => {
            out.push(0);
            out.extend_from_slice(text.as_bytes());
        }
        Err(message) => {
            out.push(1);
            out.extend_from_slice(message.as_bytes());
        }
    }
    leak(out)
}
