//! Builds the Font Awesome icons an app uses into it, from a build script.
//!
//! ```no_run
//! // build.rs
//! fn main() {
//!     innui_icons::Icons::from_file("fa.txt").write().unwrap();
//! }
//! ```
//!
//! Then `include!(concat!(env!("OUT_DIR"), "/fa_icons.rs"));` defines `FA`, a list of names and SVGs
//! for `innui::Assets`. Font Awesome Pro is used when `FONTAWESOME_PACKAGE_TOKEN` is set, and Free otherwise,
//! so the Pro icons never have to be committed anywhere.

use std::{
    collections::{HashMap, HashSet},
    env,
    error::Error,
    fmt::Write as _,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

pub const VERSION: &str = "7.3.1";

/// The icons innui's own widgets draw, which every app gets.
pub const KIT: &[&str] = &["check", "chevron-down", "eye", "eye-slash", "triangle-exclamation"];

const TOKEN: &str = "FONTAWESOME_PACKAGE_TOKEN";

#[derive(Default)]
pub struct Icons {
    names: Vec<String>,
    fallbacks: HashMap<String, String>,
    shrink: HashMap<String, f32>,
}

impl Icons {
    pub fn new<'a>(names: impl IntoIterator<Item = &'a str>) -> Self {
        Self { names: names.into_iter().map(str::to_owned).collect(), ..Self::default() }
    }

    /// Reads the names from a file, separated by spaces or lines.
    pub fn from_file(path: impl AsRef<Path>) -> Self {
        let path = path.as_ref();
        println!("cargo::rerun-if-changed={}", path.display());
        let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("can't read {}: {e}", path.display()));
        Self::new(text.split_whitespace())
    }

    /// A Free icon to draw instead when Pro isn't available.
    pub fn free_fallback(mut self, name: &str, free: &str) -> Self {
        self.fallbacks.insert(name.into(), free.into());
        self
    }

    /// Draws the icon smaller inside its box, for glyphs that look too big next to the others.
    pub fn shrink(mut self, name: &str, scale: f32) -> Self {
        self.shrink.insert(name.into(), scale);
        self
    }

    /// Writes `fa_icons.rs` into the build script's `OUT_DIR`.
    pub fn write(self) -> Result<(), Box<dyn Error>> {
        let out = PathBuf::from(env::var("OUT_DIR")?);
        self.write_to(&out.join("fa_icons.rs"), &out)
    }

    /// Writes the icons to `file`, keeping the downloaded package in `cache`.
    pub fn write_to(self, file: &Path, cache: &Path) -> Result<(), Box<dyn Error>> {
        println!("cargo::rerun-if-env-changed={TOKEN}");
        let token = env::var(TOKEN).ok().filter(|t| !t.is_empty());
        let package = if token.is_some() { "pro-solid-svg-icons" } else { "free-solid-svg-icons" };
        let tarball = download(package, token.as_deref(), cache)?;

        let mut names: Vec<&str> = Vec::new();
        let mut seen = HashSet::new();
        for name in self.names.iter().map(String::as_str).chain(KIT.iter().copied()) {
            if seen.insert(name) {
                names.push(name);
            }
        }
        let pick = |name: &str| match (token.is_some(), self.fallbacks.get(name)) {
            (false, Some(free)) => free.clone(),
            _ => name.to_owned(),
        };
        let wanted: HashSet<String> = names.iter().map(|n| key(&pick(n))).collect();
        let found = icons(&tarball, &wanted)?;

        let mut rs = String::from("pub const FA: &[(&str, &str)] = &[\n");
        let mut missing = Vec::new();
        for name in names {
            let Some(icon) = found.get(&key(&pick(name))) else {
                missing.push(name);
                continue;
            };
            let pad = (1. / self.shrink.get(name).copied().unwrap_or(1.) - 1.) * icon.height / 2.;
            let viewbox = [-pad, -pad, icon.width + 2. * pad, icon.height + 2. * pad]
                .map(|n| format!("{}", (n * 100.).round() / 100. + 0.))
                .join(" ");
            writeln!(
                rs,
                "    (\"{name}\", r#\"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{viewbox}\"><path d=\"{}\"/></svg>\"#),",
                icon.path
            )?;
        }
        if !missing.is_empty() {
            return Err(format!("Font Awesome {package} {VERSION} has no {}", missing.join(", ")).into());
        }
        rs.push_str("];\n");
        if fs::read_to_string(file).ok().as_deref() != Some(rs.as_str()) {
            fs::write(file, rs)?;
        }
        Ok(())
    }
}

struct Icon {
    width: f32,
    height: f32,
    path: String,
}

fn key(name: &str) -> String {
    let mut key = String::from("fa");
    for part in name.split('-') {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            key.extend(first.to_uppercase());
            key.push_str(chars.as_str());
        }
    }
    key
}

fn download(package: &str, token: Option<&str>, cache: &Path) -> Result<PathBuf, Box<dyn Error>> {
    let path = cache.join(format!("{package}-{VERSION}.tgz"));
    if path.exists() {
        return Ok(path);
    }
    let (registry, request) = match token {
        Some(token) => ("https://npm.fontawesome.com", Some(format!("Bearer {token}"))),
        None => ("https://registry.npmjs.org", None),
    };
    let url = format!("{registry}/@fortawesome/{package}/-/{package}-{VERSION}.tgz");
    let mut get = ureq::get(&url);
    if let Some(auth) = &request {
        get = get.header("Authorization", auth);
    }
    let bytes = get
        .call()
        .map_err(|e| format!("can't download {package} {VERSION}: {e}"))?
        .body_mut()
        .with_config()
        .limit(256 * 1024 * 1024)
        .read_to_vec()?;
    let partial = path.with_extension("part");
    fs::write(&partial, bytes)?;
    fs::rename(partial, &path)?;
    Ok(path)
}

fn icons(tarball: &Path, wanted: &HashSet<String>) -> Result<HashMap<String, Icon>, Box<dyn Error>> {
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(fs::File::open(tarball)?));
    let mut found = HashMap::new();
    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?;
        let Some(stem) = path.strip_prefix("package").ok().and_then(|p| p.to_str()).and_then(|p| p.strip_suffix(".js")) else {
            continue;
        };
        if !wanted.contains(stem) {
            continue;
        }
        let stem = stem.to_owned();
        let mut js = String::new();
        entry.read_to_string(&mut js)?;
        found.insert(stem.clone(), parse(&js).ok_or_else(|| format!("can't read {stem}.js"))?);
    }
    Ok(found)
}

fn parse(js: &str) -> Option<Icon> {
    let value = |name: &str| {
        let start = js.find(&format!("var {name} = "))? + name.len() + 7;
        Some(&js[start..start + js[start..].find(";\n")?])
    };
    let path = value("svgPathData")?;
    let path = path
        .split('\'')
        .skip(1)
        .step_by(2)
        .collect::<Vec<_>>()
        .join(" ");
    Some(Icon { width: value("width")?.parse().ok()?, height: value("height")?.parse().ok()?, path })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_become_export_keys() {
        assert_eq!(key("triangle-exclamation"), "faTriangleExclamation");
        assert_eq!(key("grid-2"), "faGrid2");
    }

    #[test]
    fn reads_an_icon_module() {
        let js = "var width = 512;\nvar height = 448;\nvar svgPathData = 'M1 2z';\n";
        let icon = parse(js).unwrap();
        assert_eq!((icon.width, icon.height, icon.path.as_str()), (512., 448., "M1 2z"));
        let duo = "var width = 640;\nvar height = 512;\nvar svgPathData = ['M1z', 'M2z'];\n";
        assert_eq!(parse(duo).unwrap().path, "M1z M2z");
    }
}
