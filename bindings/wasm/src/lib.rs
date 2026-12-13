use std::str::FromStr;

use miautar::{Background, Color, Config, Expression, Hue, Miautar, Options, Shape};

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

fn flag(key: &str, value: &str) -> Result<bool, String> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(format!("`{key}` must be true or false, got `{value}`")),
    }
}

fn parsed<T: FromStr<Err: ToString>>(value: &str) -> Result<T, String> {
    value.parse().map_err(|e: T::Err| e.to_string())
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
    let mut options = Options::new();
    for (key, value) in fields(bytes)? {
        match key {
            "command" => command = Some(value.to_string()),
            "name" => name = Some(value.to_string()),
            "normalize" => config.normalize = flag(key, value)?,
            "shape" => config.shape = Some(parsed(value)?),
            "hue" => config.hue = Some(parsed(value)?),
            "background" => options.background = parsed(value)?,
            "backgroundColor" => options.background_color = Some(parsed::<Color>(value)?),
            "expression" => options.expression = parsed(value)?,
            "size" => {
                options.size = Some(
                    value
                        .parse()
                        .map_err(|_| format!("`size` must be a whole number, got `{value}`"))?,
                )
            }
            "title" => options.title = Some(value.to_string()),
            "animate" => options.animate = flag(key, value)?,
            "idPrefix" => options.id_prefix = Some(value.to_string()),
            _ => return Err(format!("unknown field `{key}`")),
        }
    }
    Ok(Request {
        command: command.ok_or("missing command")?,
        name,
        config,
        options,
    })
}

fn vocabulary() -> String {
    format!(
        "version={}\ngeneration={}\nshape={}\nhue={}\nbackground={}\nexpression={}",
        env!("CARGO_PKG_VERSION"),
        miautar::GENERATION,
        Shape::ALL.map(Shape::name).join(","),
        Hue::ALL.map(Hue::name).join(","),
        Background::ALL.map(Background::name).join(","),
        Expression::ALL.map(Expression::name).join(","),
    )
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
        "rig" => Ok(miautar.rig(&request.options)),
        "describe" => Ok(format!("shape={}\nhue={}", miautar.shape(), miautar.hue())),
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
